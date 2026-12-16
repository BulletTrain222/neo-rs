//! Level edits: what the in-game level editor saves (this build's own feature, the user's request
//! of 2026-12-08; not in the original game and from no spec). One file per level in
//! `private/levels/<pack>.txt`, always on (the user chose one private copy over mods). A file holds
//! only the user's own choices and numbers that name things on the player's disc (a pack, a placed
//! object's index, a character); nothing read from the disc is ever written into it.
//!
//! The level's own story scripts keep working because nothing of the disc is renumbered: an edit
//! names a placed object by its index, a hidden object keeps its slot, and the things the user
//! adds have ids of their own.
//!
//! Plain text, one thing per line, `#` starts a comment line:
//!
//! ```text
//! neo-rs level 1
//! name "Reed field west"
//! start at 0 0 0 turn 180 0 0
//! object 12 at 10.5 0 -3.25 turn 90 0 0
//! object 13 hide
//! scenery 0 6320 3 at -1850 41 1120 turn 45 0 0
//! scenery 0 7168 0 hide
//! add 1 model 909 4 at 1 2 3 size 2 2 2
//! add 2 character 910 3 at 4 0 4 hide
//! solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6
//! event 4 box at 5 1 5 size 2 2 2 once if flag 300 off do show 2; flag 300 on; text "Look out!"
//! event 6 talk 2 at 4 0 6 if quest "Apples" new do say "Lucy" "Bring me 3 apples."; quest "Apples" "Find 3 apples ({apples}/3)"
//! event 7 pickup 5 do add apples 1
//! event 8 when if value apples >= 3 and quest "Apples" active do done "Apples"; give 12 1; money 50
//! point 9 at 0 0 -20 turn 180 0 0
//! path 10 dirt width 3 at 0 0 12 points 0 0 0 6 0 2 12 0 0
//! name 2 "Lucy"
//! ```
//!
//! A `path` is a walking path: a strip of ground (`PATH_LOOKS`) laid along a smooth curve through its points, which
//! are in the frame of its place (so it moves, turns and sizes as one); `loop` joins its end to its start. An added
//! character can walk along one (`add ... walks 10`). `name ID "..."` names a piece (the editor's Hierarchy shows it).
//! A solid ending in `invisible` is met as any other but not drawn in the game (an invisible wall). A solid is a
//! `box`, a `ramp`, a `cylinder` (standing on its oval, W by D) or `steps` (a flight rising along its depth, met as a
//! ramp is: the game's own stairs are a ramp, SPEC-0018 Pack 1056).
//!
//! The game's own pieces: `savepoint ID at ...` is a save point as the game's (its glow, the "Save Game" prompt and
//! the save screen); `door ID go PACK POINT [exit] at ... turn ... size W H D` (or `warp PACK ENTRY`) a door that
//! shows the game's "Enter" (or "Exit") prompt and takes the hero there on Square; `chest ID PACK GROUP [item N COUNT
//! | money N] at ... turn ...` a chest that looks like chest GROUP of world PACK on the disc and opens as the game's
//! chests open, once in the saved game; `breakable ID PACK INDEX [item N COUNT | money N] [once] at ... turn ...` a
//! thing that looks like breakable INDEX of world PACK and breaks as the game's breakables break, dropping its reward.
//! A door ending in `touch` is an area exit (docs/EDITOR-ROADMAP.md part 51): it takes the hero on as he walks into it,
//! with no prompt and no press, as the game's doors whose callback has no prompt do (SPEC-0006 Doors, step 5), with the
//! game's fades. `mapicon ID main|side|treasure "LABEL" at ...` is an icon on the world's map page (part 51), in the
//! art of the game's main-quest, side-quest or treasure icons, with its label over it when the cursor is on it.
//!
//! The land of a user's world: `hill ID SHAPE at ... turn ... size W H D` raises the ground over a W by D footprint by
//! H in the shape (`HILL_SHAPES`; a dip and a pit go down), hills adding up where they meet; `water ID wade|deep [back
//! N] at ... turn ... size W 1 D` a sheet of water W by D whose surface is at the place's height: wading water can be
//! walked through (deeper than the game's limit it drowns, as the game's deep pools), deep water is the game's deadly
//! water (falling in, the hero comes back at point N, 0 the world's start, with 5 HP less; with no point, game over).
//! A hill can also be rock (from `ROCK_SHAPES` on): a cliff, a cave, a tunnel or steps, standing on the ground under
//! its middle with sheer sides, met as the solids are. `paint ID LOOK [square] at ... turn ... size W H D` paints the
//! ground over an oval (or a rectangle) W by D in one of the floor's looks (`GROUNDS`), or with `texture PACK N` in a
//! texture of a disc world's ground (docs/EDITOR-ROADMAP.md part 40), `repeat S` units a copy, its edge `soft E`.
//! A sculpted world's terrain has `layer N LOOK [repeat S]` lines after its `terrain` line: the looks its texture brush
//! paints over the floor, their weights in the land file (`terrain.rs`).
//!
//! The editor's own (docs/EDITOR-ROADMAP.md part 43, as Unity's Hierarchy; the game never reads them): `group ID
//! "NAME" [in GROUP] [hide] [lock]` is a folder of the Hierarchy (its id shared with the pieces'), and `editor ID [in
//! GROUP] [hide] [lock]` (after piece ID's line, as `name`) puts a piece in a group; `hide` leaves it (or what is in the
//! group) out of the editor's view, `lock` keeps the Scene view from picking or moving it.
//!
//! Cutscenes: `camera ID [fov DEG] at ... turn YAW PITCH ROLL` is a camera (a view, as Unity's Camera: its yaw and
//! pitch aim it, a positive pitch looking down; DEG its vertical field of view). The actions `camera ID [look]` (the
//! view cut to it, turned to the hero with `look`), `glide ID SECONDS` (the view moving there), `camera off` (back to
//! the hero's camera), `line PACK N` (line N of world PACK's own text, in the game's box) and `movie N` (one of the
//! disc's movies) make scenes; a shot holds the hero and lasts until the next one, `camera off` or the actions' end.
//!
//! Events (this build's own quests): what sets one off (`box` or `cylinder`: walking into its area; `talk N`,
//! `pickup N`, `defeat N`: an added character talked to, an added item picked up, an added character defeated;
//! `enter`: the world entered; `when`: its tests coming true), how often (`once`: once a visit; `once ever`: once in
//! the saved game), its tests (`if` ... `and` ...) and its actions (`do` ...; ...). Quest values, quests and the
//! `once ever` events are kept with the saved game (`Progress`).
//!
//! A `scenery` line names a piece of the level's own scenery mesh: the tree it is drawn from (0 for
//! the level tree, then the instances), the leaf's byte offset in that tree, and the piece's number
//! among the leaf's connected pieces (`pieces`). A moved piece's `at` is where the middle of its
//! bottom now stands; turn and size are about that point.
//!
//! A place is `at x y z` (world units), `turn yaw pitch roll` (degrees) and `size x y z` (scale for
//! things, the extent for solids and event areas); each part may be left out (0, 0 and 1). Lines
//! that can't be read are kept as errors with their line numbers and skipped, so one bad line
//! doesn't lose the rest of the level.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::terrain::{GroundTexture, Layer, Terrain};

/// The first line of every file; the number is the format's version.
pub const HEADER: &str = "neo-rs level 1";

/// Where and how a thing stands: position, turn in degrees (yaw about the up axis, then pitch,
/// then roll) and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub at: [f32; 3],
    pub turn: [f32; 3],
    pub size: [f32; 3],
}

impl Default for Place {
    fn default() -> Self {
        Place { at: [0.0; 3], turn: [0.0; 3], size: [1.0; 3] }
    }
}

/// A change to one of the level's own placed objects (type 29), by its index.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ObjectEdit {
    /// The new place, or `None` to keep the disc's.
    pub place: Option<Place>,
    pub hidden: bool,
}

/// What an added thing is. Each names something on the player's disc by number.
#[derive(Clone, Debug, PartialEq)]
pub enum Thing {
    /// Placed object `object` of world pack `pack`, drawn here (its look only).
    Model { pack: u32, object: u32 },
    /// A character (townsfolk, critter or enemy): placement record `ordinal` of character region
    /// `region` (the developer menu's spawner names them the same way).
    Character { region: u32, ordinal: u32 },
    /// A pickup of item `id`.
    Item { id: u32 },
    /// A copy of piece `piece` of world pack `pack`'s scenery (`SceneryKey`: the scene's tree and leaf and the
    /// connected run of the leaf's triangles), its look only: a tree, a bed of flowers or a stretch of cliff from a
    /// world of the disc. Its place puts the middle of the piece's bottom.
    Scenery { pack: u32, tree: u32, leaf: u32, piece: u32 },
    /// A copy of every piece of world pack `pack`'s scenery standing within `radius` of (x, z) there and no wider
    /// than the circle (a tree with its trunk and each layer of its leaves, a bed of flowers, a boulder), its look
    /// only. Its place puts that point at the bottom of the lowest piece. `walls` (`walls W D YAW`): the footprint of
    /// the building it copies (its width, depth and turn in that world, round the point): of a bigger piece that
    /// reaches in (a street's walls joined from house to house), the upright triangles standing on it are taken too,
    /// so a copied house has its walls (the user's report, 2026-12-12: roofs, doors and stairs but no walls).
    SceneryNear { pack: u32, at: [f32; 2], radius: f32, walls: Option<[f32; 3]> },
}

/// How far round its point a `SceneryNear` copy reaches.
pub const SCENERY_NEAR: (f32, f32) = (0.5, 60.0);

/// A thing the user put in the level.
#[derive(Clone, Debug, PartialEq)]
pub struct Added {
    pub thing: Thing,
    pub place: Place,
    /// Hidden until an event shows it.
    pub hidden: bool,
    /// A character's walking path, by its id (it walks along it, from the point nearest it).
    pub walks: Option<u32>,
    /// An enemy that waits hidden under the ground at its place and comes up as the hero comes within this many units
    /// (the game's emerge, SPEC-0038 Behavior 40).
    pub emerge: Option<f32>,
    /// What stops the hero at an added model or scenery copy (`solid own|box|off`; a character or an item is always
    /// `Own`).
    pub solid: Collide,
    /// A character that acts as the game placed it (`own`, docs/EDITOR-ROADMAP.md part 26): its record's own
    /// behaviour, talk, alarm and drop are kept (an added character otherwise stands, with none of them). What a
    /// world's import writes for the characters it brings.
    pub own: bool,
    /// With `own`, a character that stays (`own stay [R]`, docs/EDITOR-ROADMAP.md part 62): it keeps its record's own
    /// talk, looks, alarm and drop but stands where it is put (0: it greets the hero and turns back to its way), or
    /// keeps its own ways within R of its place, walking back when it strays further. An enemy keeps its own.
    pub stay: Option<f32>,
    /// What a character drops and keeps when it is defeated (part 28).
    pub fight: Fight,
    /// An item for sale (part 30): its price, and how many can be bought.
    pub sale: Option<Sale>,
}

/// An added item for sale (docs/EDITOR-ROADMAP.md part 30): the words `price P` (or `price never`, the game's
/// never-affordable price) and `stock N` on an item's line. It is one of the game's own shop items (SPEC-0050
/// section 3: a world item with flag byte 1, its price the record's fixed count): the hero buys it at the Buy prompt
/// by the game's rules (the price against the wallet and its messages, the carry limit, equipment, stat-up items and
/// maps taken from the counter, the rest copied so it can be bought again). `stock` is this build's own: once that
/// many are bought in the saved game it is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sale {
    pub price: i16,
    pub stock: Option<u32>,
}

/// The prices an item may have (the disc's shops ask 20 to 10,000), the never-affordable price (SPEC-0050 section
/// 3, shown as "Exorbitant!") and how many a stock may hold.
pub const SALE_PRICES: (i16, i16) = (0, 10_000);
pub const SALE_NEVER: i16 = 0x7FFF;
pub const SALE_STOCK: (u32, u32) = (1, 99);

/// A shop (docs/EDITOR-ROADMAP.md part 30; this build's own grouping of the game's shop items): the added items for
/// sale standing in its area (a box, `at` its bottom's middle) are its stock. `times F` multiplies their prices as
/// the game's price multiplier does (SPEC-0050 section 5: the price times F, cut to a whole number, at most 32767);
/// `keeper ID` names an added character the shop needs: while it is defeated, hidden or gone nothing in the shop can
/// be bought; `off` shuts it until a `shop ID` action opens it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shop {
    pub place: Place,
    pub times: f32,
    pub keeper: Option<u32>,
    pub off: bool,
}

pub const SHOP_TIMES: (f32, f32) = (0.1, 10.0);
pub const SHOP_SIZE: [f32; 3] = [8.0, 4.0, 8.0];

impl Shop {
    /// Whether a world point is inside its area.
    pub fn contains(&self, p: Vec3) -> bool {
        let l = self.place.local(p);
        let [w, h, d] = self.place.size;
        l[0].abs() <= w * 0.5 && (-EVENT_FLOOR_SLACK..=h).contains(&l[1]) && l[2].abs() <= d * 0.5
    }

    /// A price in this shop.
    pub fn price(&self, price: i16) -> i16 {
        if price == SALE_NEVER || self.times == 1.0 { price } else { ((price as f32 * self.times) as i32).clamp(0, 32767) as i16 }
    }
}

/// An enemy's drops, alarm group and kill memory (docs/EDITOR-ROADMAP.md part 28): the words `drop ITEM [CHANCE]`
/// (again for more), `money N`, `alarm G` and `stays` on an added character's or a spawner's line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fight {
    /// Items dropped where it falls, each with its chance in percent (100: always), rolled at the fall.
    pub drops: Vec<(u32, u8)>,
    /// NeoPoints dropped where it falls, as the game's coins.
    pub money: u32,
    /// Its alarm group (SPEC-0038 Behavior 3: an enemy that sees the hero wakes the others of its group).
    pub alarm: Option<u8>,
    /// Once defeated it stays gone, in this saved game (a spawner: once its waves are cleared it never starts again).
    pub stays: bool,
}

/// The most NeoPoints a fall drops.
pub const FIGHT_MONEY: u32 = 10_000;

/// Enemies that come in waves (docs/EDITOR-ROADMAP.md part 28): copies of a disc character record brought in at
/// random places in its area (`place`: a box, `at` its bottom's middle), one each `every` seconds, `count` in a wave,
/// no more than `alive` standing at once; once a wave is all defeated the next comes after `rest` seconds. It starts
/// when the hero walks into its area, or (`off`) only with a `spawn ID` action. Its enemies come at the hero.
#[derive(Clone, Debug, PartialEq)]
pub struct Spawner {
    pub region: u32,
    pub ordinal: u32,
    pub place: Place,
    pub count: u32,
    /// None: the whole wave may stand at once.
    pub alive: Option<u32>,
    pub every: f32,
    pub waves: u32,
    pub rest: f32,
    pub off: bool,
    pub fight: Fight,
}

/// A spawner's defaults, and the ranges each setting may take.
pub const SPAWN_COUNT: u32 = 3;
pub const SPAWN_COUNTS: (u32, u32) = (1, 50);
/// No more than 15 stand at once (the game's block of characters holds 15, SPEC-0006 Blocks).
pub const SPAWN_ALIVE: (u32, u32) = (1, 15);
pub const SPAWN_EVERY: f32 = 2.0;
pub const SPAWN_EVERIES: (f32, f32) = (0.1, 60.0);
pub const SPAWN_WAVES: (u32, u32) = (1, 20);
pub const SPAWN_REST: f32 = 3.0;
pub const SPAWN_RESTS: (f32, f32) = (0.0, 600.0);
pub const SPAWN_SIZE: [f32; 3] = [10.0, 4.0, 10.0];

impl Spawner {
    /// Whether a world point is inside its area.
    pub fn contains(&self, p: Vec3) -> bool {
        let l = self.place.local(p);
        let [w, h, d] = self.place.size;
        l[0].abs() <= w * 0.5 && (-EVENT_FLOOR_SLACK..=h).contains(&l[1]) && l[2].abs() <= d * 0.5
    }

    /// How many may stand at once.
    pub fn most(&self) -> u32 {
        self.alive.unwrap_or(self.count).min(self.count).max(1)
    }
}

/// What stops the hero at an added model or scenery copy (this build's own setting; the level editor's Inspector
/// changes it). Left out of a line, it is `Own`, as files written before it was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Collide {
    /// A disc model's own walls and floors, at its own size (the ones the catalogue marks `solid`); a scenery copy
    /// and the other models have none.
    #[default]
    Own,
    /// A box round what it draws, at any size and turn: the hero walks into it and stands on its top.
    Box,
    /// Nothing: the hero walks through it (a solid model's own walls and floors are left out).
    Off,
}

impl Collide {
    pub const ALL: [Collide; 3] = [Collide::Own, Collide::Box, Collide::Off];

    /// The word after `solid` in a file.
    pub fn word(self) -> &'static str {
        match self {
            Collide::Own => "own",
            Collide::Box => "box",
            Collide::Off => "off",
        }
    }

    pub fn from_word(w: &str) -> Option<Collide> {
        Collide::ALL.into_iter().find(|c| c.word() == w)
    }
}

/// The box solid round an added thing's drawn points (`Collide::Box`): `lo` and `hi` are the corners of the box of its
/// points in its own frame (before its place's size), `place` where it stands. The box is turned with it and sized by
/// its size (a mirrored size counts as its width); its `at` is the middle of its bottom face, as a solid's.
pub fn drawn_box(place: &Place, lo: Vec3, hi: Vec3) -> Solid {
    let [sx, sy, sz] = place.size;
    let bottom = [(lo[0] + hi[0]) / 2.0 * sx, lo[1] * sy, (lo[2] + hi[2]) / 2.0 * sz];
    // A size below 0 mirrors the points: the low face is then at the top, so the bottom is the other one.
    let bottom = if sy < 0.0 { [bottom[0], hi[1] * sy, bottom[2]] } else { bottom };
    let size = [((hi[0] - lo[0]) * sx).abs(), ((hi[1] - lo[1]) * sy).abs(), ((hi[2] - lo[2]) * sz).abs()];
    Solid { shape: Shape::Box, place: Place { at: place.point(bottom), turn: place.turn, size }, invisible: true }
}

/// How near the hero comes before an `emerge` enemy comes up: 1 to 50 units.
pub const EMERGE_DISTANCE: (f32, f32) = (1.0, 50.0);

/// How far a character that stays (`own stay R`, part 62) may go from its place: 0 (standing) to this.
pub const STAY_RADIUS: f32 = 100.0;

/// A box in a world of the disc inside which the level's own floors and walls are gone (its ground grid's floors and
/// its wall records; the scenery stays drawn, the placed objects keep theirs). `at` is the middle of its bottom face.
/// Where nothing at all is under it, its bottom is the game's deadly ground (a pit): the hero comes back at point
/// `back` (0 the start) with 5 health less, or with no `back` the game is over. With `objects` the placed objects'
/// own floors and walls inside it go too (the objects stay drawn); with `boxes` the level's own collision shapes whose
/// middle is inside it (its push boxes, flat walls, spheres and cylinders).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub place: Place,
    pub back: Option<u32>,
    pub objects: bool,
    pub boxes: bool,
}

impl Cut {
    /// Whether a world point is inside it.
    pub fn contains(&self, p: Vec3) -> bool {
        let l = self.place.local(p);
        let [w, h, d] = self.place.size;
        l[0].abs() <= w * 0.5 && (0.0..=h).contains(&l[1]) && l[2].abs() <= d * 0.5
    }

    /// Whether (x, z) is over or under it.
    pub fn over(&self, x: f32, z: f32) -> bool {
        let l = self.place.local([x, self.place.at[1], z]);
        l[0].abs() <= self.place.size[0] * 0.5 && l[2].abs() <= self.place.size[2] * 0.5
    }
}

/// One of the game's boss fights put in a world: its boss (`fight`, one of `BOSS_FIGHTS`) stands at the place, still,
/// until the hero comes within `near` units (0: only a `fight` action starts it). Then the hero is taken to the boss's
/// own arena for the game's fight there, staged by that world's own script (its scenes, cameras, music, walls and
/// ending). Won, he comes back, to point `back` (0 the start; None where he stood), the boss is gone for good in this
/// saved game and the `defeat ID` events run. With `kit` the fight is played with the game's own things for that point
/// of the story (and he comes back as he went); else with his own, and he keeps what is left. `hidden` until an event
/// shows it. A fight that ends without a win runs the `lost ID` events (part 55). The Cloud Beast (`cloud`) has no arena
/// of its own (SPEC-0062): it is fought here, where it stands, on six points (`cloud_ring`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boss {
    pub fight: u32,
    pub place: Place,
    pub near: f32,
    pub back: Option<u32>,
    pub kit: bool,
    pub hidden: bool,
}

/// The boss fights a `boss` line names: this build's own words for the game's fights that end in a boss's defeat. Part
/// 55 added the Cloud Beast (fought where it stands), the Darkest Faerie's final fight, Queen Fyora's chamber and the
/// Meridell arena's five rounds.
pub const BOSS_FIGHTS: [&str; 18] = [
    "juppie1", "gnarfas", "serpent", "knight", "juppie3", "ixi", "king", "gelert", "draik", "sisters", "cloud", "darkest", "fyora", "arena1", "arena2", "arena3", "arena4", "arena5",
];

/// Whether boss fight `fight` is fought in the world its boss stands in, not in an arena of the disc: only the Cloud
/// Beast's, which has no arena (SPEC-0062: no placed encounter; SPEC-0010 Arena: any six points will do).
pub fn boss_fought_here(fight: u32) -> bool {
    BOSS_FIGHTS.get(fight as usize) == Some(&"cloud")
}

/// How far the Cloud Beast's six points lie from their middle, and its middle from the boss, when the world has no
/// point pieces 101 to 106 (this build's own; SPEC-0010's test setup watches from about 20 units).
pub const CLOUD_RING: f32 = 20.0;

/// The Cloud Beast's six points round a boss piece with no point pieces 101 to 106 (SPEC-0010 Arena: "a synthetic ring
/// of six points with position and facing also works"): on a ring of radius `CLOUD_RING` whose middle lies
/// `CLOUD_RING` ahead of the boss, the first at the boss's place, then every 60 degrees, each facing the middle.
pub fn cloud_ring(place: &Place) -> [([f32; 3], [f32; 3]); 6] {
    let f = place.axes()[2];
    let l = f[0].hypot(f[2]).max(1e-6);
    let f = [f[0] / l, 0.0, f[2] / l];
    let at = place.at;
    let middle = [at[0] + f[0] * CLOUD_RING, at[1], at[2] + f[2] * CLOUD_RING];
    // The way from the middle to the first point (the boss), turned by 60 degrees a point.
    let a0 = (-f[0]).atan2(-f[2]);
    std::array::from_fn(|k| {
        let a = a0 + k as f32 * std::f32::consts::FRAC_PI_3;
        let d = [a.sin(), 0.0, a.cos()];
        ([middle[0] + d[0] * CLOUD_RING, at[1], middle[2] + d[2] * CLOUD_RING], [-d[0], 0.0, -d[2]])
    })
}
/// How near the hero comes before a boss fight starts, when the line doesn't say; and the most it can be.
pub const BOSS_NEAR: f32 = 8.0;
pub const BOSS_NEAR_MOST: f32 = 50.0;

/// The shape of a solid or an event area. Each stands on its place's point (`at` is the middle
/// of the bottom face) and is sized by `size` (width, height, depth; a cylinder's width and depth
/// are its oval's). A ramp rises from its front edge (the place's turned −Z side) to its full
/// height at the back; steps rise the same way, in steps (`stair_treads`). Solids are boxes, ramps,
/// cylinders and steps; event areas are boxes and cylinders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Box,
    Ramp,
    Cylinder,
    Steps,
}

/// A solid the user built: the hero stands on it and is stopped by it. An invisible one is met the same way but not
/// drawn in the game (the editor shows it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub shape: Shape,
    pub place: Place,
    pub invisible: bool,
}

/// What sets an event off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// The hero walks into the event's area (its shape and place).
    Area,
    /// The hero talks to an added character (Square beside it), by its id.
    Talk(u32),
    /// The hero talks to one of the world's own townsfolk (a character the disc world puts there), by its name: while
    /// the event can run, its Square starts the event instead of the character's own talk.
    Town(String),
    /// The hero presses Square at an added chest that has a key without carrying the key, by the chest's id.
    Locked(u32),
    /// The hero picks up an added item, by its id.
    Pickup(u32),
    /// An added character is defeated, by its id.
    Defeat(u32),
    /// The hero comes into the world (each time it is entered).
    Enter,
    /// Its tests come true (they are looked at every tick; it runs again only after they have stopped holding).
    When,
    /// A timer that a `timer` action started runs out, by its name.
    Timer(String),
    /// An added breakable breaks (by a hit, a blast, its chain or a `break` action), by its id.
    Broken(u32),
    /// A spawner's wave is all defeated: any wave, or (`wave`) that one, from 1.
    Cleared { id: u32, wave: Option<u32> },
    /// Something is bought (part 30): anything, or that added item, or anything from that shop.
    Bought(Option<u32>),
    /// The hero dies here (part 34), as an area's death callback runs (SPEC-0055 section 5): on a death from a hit,
    /// a hazard's hurt, deadly ground or deep water, not from a kill (a script kill skips the callback). `spare`
    /// (the callback's flag 1) skips the game's death: he stays standing at 0 HP, so its actions should heal him and
    /// put him somewhere; without it the game's death runs too, and its actions run while he is down.
    Died { spare: bool },
    /// The hero walks out of the event's area (part 35; this build's own): not when a warp or a move takes him out.
    Leave,
    /// An added character, by its id, walks into the event's area (part 35; this build's own).
    Enters(u32),
    /// The hero's attack, shot or Mote power meets the event's area (part 35; this build's own).
    Hit,
    /// A minigame (part 39), by its id, ends won, or lost.
    Won(u32),
    Lost(u32),
    /// The hero uses an item (part 47): any, or that item, from the quick panel or the item screen, and the game's use
    /// goes through (one is taken). With `instead`, while the event can run it takes the use as a level script's use
    /// hook takes it (SPEC-0021 Use-request gate, items 2 and 3): nothing is used or taken (the item screen plays its
    /// refusal cue 0xA2), and the event runs.
    Used { item: Option<u32>, instead: bool },
    /// A dig site (part 48), by its id, has been dug up: its dig is over and its reward dropped.
    Dug(u32),
    /// The hero presses Square in the event's area (part 50; this build's own): while he stands in it and the event
    /// can run, these words are the HUD's Square caption (SPEC-0023 sections 30 and 33), as the game's own prompts show
    /// theirs.
    Press(String),
    /// A puzzle piece of the level's (part 53; this build's own) changes: a plate, hit switch or statue goes on or
    /// off (a statue is on while it faces as its line puts it), a gate gets all the way open (on) or shut (off), a
    /// reaction starts (on) or is idle again (off). `on` None: either way.
    Switched { id: u32, on: Option<bool> },
    /// A petpet joins the hero (part 54; SPEC-0047 Acquisition): a wild petpet he fed has eaten and becomes his live
    /// petpet; any kind, or that kind (`PET_KINDS`).
    Petpet(Option<u8>),
    /// A button pressed (part 87; this build's own, for minigames): `BUTTONS[button]`, by the game's action on it, read
    /// from the game's virtual pad (the keys and the controller as the player bound them); with `hold_ms`, held that
    /// many thousandths of a second (once a hold: not again until it is let go); with `mode`, only while that mode piece
    /// is on.
    Button { button: u8, hold_ms: Option<u32>, mode: Option<u32> },
    /// Value `name` runs out (part 88; this build's own, for minigames): an action (`set`, `add`, `random`) or a life
    /// lost while a mode with `lives NAME` is on takes it from above 0 to 0 or below.
    Out(String),
    /// A copy of an added thing or effect, by the piece's id, goes because its time ran out (part 89; this build's own):
    /// not when a `despawn` takes it, nor when it is picked up or defeated (`pickup` and `defeat` see those). In the
    /// event's actions the piece's id means that copy.
    Gone(u32),
    /// Two things come to touch (part 90; this build's own): on each side the hero (any player in the world) or a
    /// piece (an added thing, effect, point or block, with each copy a spawn made of it; a list: any of its pieces),
    /// within `within_cm` hundredths of a unit across. It runs as they meet, and again only after they have been apart.
    /// In the event's actions `b`'s id (`a`'s, when `b` is the hero) means the piece that touched.
    Touch { a: Toucher, b: Toucher, within_cm: Option<u32> },
    /// A piece (an added model, character, item or scenery, with each copy of it; a list: any of its pieces) hit by
    /// the hero's blows (part 90; this build's own): it runs at each one's `times`th hit, and again at every `times`
    /// more. In the event's actions the piece's id means the one hit.
    HitPiece { id: u32, times: u32 },
}

/// One side of a `touch` trigger (part 90): the hero, or a piece by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toucher {
    Hero,
    Piece(u32),
}

impl Toucher {
    /// The piece's id (None for the hero).
    pub fn piece(self) -> Option<u32> {
        match self {
            Toucher::Hero => None,
            Toucher::Piece(id) => Some(id),
        }
    }

    pub fn word(self) -> String {
        self.piece().map_or_else(|| "hero".to_string(), |id| id.to_string())
    }
}

/// The pieces a `touch` touches with (part 90): those with a place in play.
pub const TOUCHABLE: [&str; 7] = ["model", "character", "item", "scenery", "effect", "point", "block"];
/// The pieces a `hit PIECE` and `hits` count blows on (part 90): the added things.
pub const HITTABLE: [&str; 4] = ["model", "character", "item", "scenery"];

/// The buttons a `button` trigger names (part 87): the game's action on each, as the control bindings name them
/// (bindings.rs: "Jump", "Attack", "Use, talk", "Item panel", "Guard", "Run", the other shoulder buttons, the sticks'
/// presses and the D-pad's quick-item directions), and the PS2 button it stands for, which is read too. `attack` is
/// Circle or R2, as the game attacks with either.
pub const BUTTONS: [(&str, &str); 14] = [
    ("jump", "cross"),
    ("attack", "circle"),
    ("talk", "square"),
    ("items", "triangle"),
    ("guard", "l1"),
    ("run", "r1"),
    ("l2", "l2"),
    ("r2", "r2"),
    ("l3", "l3"),
    ("r3", "r3"),
    ("up", "up"),
    ("down", "down"),
    ("left", "left"),
    ("right", "right"),
];
/// `BUTTONS`' words, as the file writes them.
pub const BUTTON_WORDS: [&str; 14] = {
    let mut w = [""; 14];
    let mut i = 0;
    while i < 14 {
        w[i] = BUTTONS[i].0;
        i += 1;
    }
    w
};
/// The longest a `button ... hold` may ask for, in seconds.
pub const BUTTON_HOLD_MOST: f32 = 600.0;

/// A button by its word or its PS2 button's (`BUTTONS`; `use` is `talk`), any case.
pub fn button_of(word: &str) -> Option<u8> {
    let w = word.to_ascii_lowercase();
    let w = if w == "use" { "talk".to_string() } else { w };
    BUTTONS.iter().position(|(a, b)| *a == w || *b == w).map(|k| k as u8)
}

/// A button's word, as the file writes it.
pub fn button_word(k: u8) -> &'static str {
    BUTTONS.get(k as usize).map_or("jump", |b| b.0)
}

/// The ticks (60 a second) a hold of `ms` thousandths of a second takes, at least one.
pub fn hold_ticks(ms: u32) -> u32 {
    ((ms as u64 * 60).div_ceil(1000) as u32).max(1)
}

impl Trigger {
    /// Whether the event has an area of its own (its shape and size count): walked into or out of, entered, hit or
    /// pressed in.
    pub fn has_area(&self) -> bool {
        matches!(self, Trigger::Area | Trigger::Leave | Trigger::Enters(_) | Trigger::Hit | Trigger::Press(_))
    }
}

/// How often an event runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Once {
    /// Every time it is set off.
    #[default]
    Always,
    /// The first time each visit to the world.
    Visit,
    /// The first time in the saved game.
    Ever,
}

/// A comparison of two numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Op {
    pub const ALL: [Op; 6] = [Op::Eq, Op::Ne, Op::Lt, Op::Le, Op::Gt, Op::Ge];
    /// Whether `a op b`.
    pub fn holds(self, a: i32, b: i32) -> bool {
        match self {
            Op::Eq => a == b,
            Op::Ne => a != b,
            Op::Lt => a < b,
            Op::Le => a <= b,
            Op::Gt => a > b,
            Op::Ge => a >= b,
        }
    }
    pub fn word(self) -> &'static str {
        match self {
            Op::Eq => "=",
            Op::Ne => "!=",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
        }
    }
    pub fn from_word(w: &str) -> Option<Op> {
        Op::ALL.into_iter().find(|o| o.word() == w).or(if w == "==" { Some(Op::Eq) } else { None })
    }
}

/// Where a quest stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestIs {
    /// Not started.
    New,
    /// Started and not done.
    Active,
    Done,
}

impl QuestIs {
    pub fn word(self) -> &'static str {
        match self {
            QuestIs::New => "new",
            QuestIs::Active => "active",
            QuestIs::Done => "done",
        }
    }
}

/// Where a dig site stands (part 48's `dig ID new|held|dug` test): its map not held yet, held and not dug, or dug.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DigIs {
    New,
    Held,
    Dug,
}

impl DigIs {
    pub fn word(self) -> &'static str {
        match self {
            DigIs::New => "new",
            DigIs::Held => "held",
            DigIs::Dug => "dug",
        }
    }
}

/// A test an event waits for (all of an event's tests must hold).
#[derive(Clone, Debug, PartialEq)]
pub enum Test {
    /// A story flag set (`on`) or clear.
    Flag { flag: u32, on: bool },
    /// A quest value, a number the events keep (0 until set), saved with the game.
    Value { name: String, op: Op, n: i32 },
    /// How many of an item the hero carries.
    Item { id: u32, op: Op, n: i32 },
    /// The hero's Neopoints.
    Money { op: Op, n: i32 },
    /// Where a quest stands.
    Quest { name: String, is: QuestIs },
    /// A quest's step (part 49): 0 before it starts, its step's number while it is under way, and once it is done
    /// one more than its last step (`UserQuest::done_step`).
    Step { name: String, op: Op, n: i32 },
    /// How many of a spawner's enemies stand now (an added character: 1 while it stands, else 0).
    Alive { id: u32, op: Op, n: i32 },
    /// An added character's health (0 once it is down or gone).
    Hp { id: u32, op: Op, n: i32 },
    /// The hero's health (part 35).
    HeroHp { op: Op, n: i32 },
    /// The hero's feet within `r` of a point or an added thing, by its id (part 35).
    Near { id: u32, r: f32 },
    /// Which hero is played (SPEC-0053's active hero: 0 Tor, 1 Roberta).
    Hero(u32),
    /// A roll of `n` in 100, made each time the test is looked at (part 35; this build's own).
    Chance(u32),
    /// The whole seconds since the hero came into the world.
    Time { op: Op, s: i32 },
    /// Whether movie `n` has played in this game (HasMoviePlayed's word, SPEC-0026 Movie queue) or not.
    Movie { n: u32, seen: bool },
    /// The whole seconds on the HUD clock (SPEC-0023 section 31's timer value; part 39), whether it shows or not.
    Clock { op: Op, s: i32 },
    /// A minigame's score (part 39; `GameKind` says what each counts).
    Score { id: u32, op: Op, n: i32 },
    /// The element of the Mote in one of the played hero's Mote words (part 47; SPEC-0021 Equipment slots: 0 armour,
    /// 1 shield, 2 weapon), 1 to 7 (`ELEMENTS`), or 0: the word is empty.
    Mote { word: u8, element: u8 },
    /// Where a dig site stands (part 48).
    Dig { id: u32, is: DigIs },
    /// Part 53: a plate, hit switch or statue on (a statue is on while it faces as its line puts it), or off.
    Switch { id: u32, on: bool },
    /// Part 53: a gate all the way open, or all the way shut.
    Gate { id: u32, open: bool },
    /// Part 53: a statue facing `degrees` (0 to 359, whole) from its line's facing, its turn over.
    Facing { id: u32, degrees: i32 },
    /// Which petpet the hero has (part 54): his live petpet's kind as the game's own query reads it
    /// (GetPlayerPetPetType, SPEC-0047 Script query: none once its remaining time is below 1). None: no petpet;
    /// `PET_ANY`: any petpet; else that kind.
    Petpet(Option<u8>),
    /// How many players are in the game (part 57; this build's own): 1 alone, 2 to 4 in co-op on one computer or
    /// online.
    Players { op: Op, n: i32 },
    /// Part 88 (this build's own): the best this world keeps for value `name` (`best NAME`; 0 while none is kept)
    /// against a number (`than` Some), or (`than` None, `best NAME beaten`) value `name` now above it.
    Best { name: String, than: Option<(Op, i32)> },
    /// Part 89 (this build's own): how many copies of an added thing or effect a `spawn` made stand now (`id` None:
    /// every thing spawned).
    Spawned { id: Option<u32>, op: Op, n: i32 },
    /// Part 90 (this build's own): how many times the hero's blows have hit an added thing and its copies this visit.
    Hits { id: u32, op: Op, n: i32 },
}

/// The kinds of petpet a hero can have (SPEC-0047 G1: the kinds whose wild petpets join him; one of kind 8 reads as
/// kind 7, so none is ever kind 8).
pub const PET_KINDS: [u8; 5] = [0, 1, 3, 6, 7];
/// The `petpet any` test's kind (the game's own pet-kind gate takes 255 for any kind, SPEC-0047 Slot 38 predicate).
pub const PET_ANY: u8 = 255;

/// A `petpet` test's word: none, any or the kind.
pub fn pet_word(k: Option<u8>) -> String {
    match k {
        None => "none".into(),
        Some(PET_ANY) => "any".into(),
        Some(k) => k.to_string(),
    }
}

/// What an event does, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Go to world `pack`, arriving at its entry record `entry` (0 is a new world's start).
    Warp { pack: u32, entry: u32 },
    /// Go to an entry point (a `point` line) of world `pack`.
    Go { pack: u32, point: u32 },
    /// Show a text box with this line (no speaker).
    Text(String),
    /// Show a text box with a speaker's name over it.
    Say { who: String, text: String },
    /// Show (or hide) an added thing by id.
    Show(u32),
    Hide(u32),
    /// Set or clear a story flag.
    Flag { flag: u32, on: bool },
    /// Set a quest value, or add to it (a negative number takes away).
    Set { name: String, n: i32 },
    Add { name: String, n: i32 },
    /// Give the hero some of an item, or take them away.
    Give { item: u32, n: u32 },
    Take { item: u32, n: u32 },
    /// Neopoints given (or taken, below 0).
    Money(i32),
    /// The heroes' health and magic filled.
    Heal,
    /// Start a quest, or change its step's text (shown in the quest list on the screen).
    Quest { name: String, text: String },
    /// Finish a quest.
    Done(String),
    /// A user's quest moved to step `to` (part 49), or (None, `next`) on to its next step; past its last step it is
    /// done. A quest not started yet starts. The steps it passes give their rewards, and finishing it its own.
    Step { name: String, to: Option<u32> },
    /// Wait this many seconds before the next action.
    Wait(f32),
    /// The game's save screen opened, as a save point opens it (the user's worlds have none of the disc's).
    Save,
    /// Line `n` of world `pack`'s own text (its dialogue line table, SPEC-0022), shown as the game shows its lines.
    Line { pack: u32, n: u32 },
    /// The view cut to camera `id` (turned to look at the hero when `look`, or at added model or character `at`),
    /// played as the game plays a scripted camera (SPEC-0027): it holds the hero, and stays until the next shot,
    /// `camera off` or the actions' end.
    Camera { id: u32, look: bool, at: Option<u32> },
    /// The view moving from where it is to camera `id` over `seconds` (an eased track); the next action waits for it.
    Glide { id: u32, seconds: f32 },
    /// The view back to the hero's camera.
    CameraOff,
    /// One of the disc's movies (0 to `MOVIES - 1`), queued as the game queues its movies (SPEC-0026).
    Movie(u32),
    /// A character the user added (`who` Some(id)) or the hero (None) walks to point `point` of this world as the
    /// game's script walks go (SPEC-0030 WalkEntity and WalkHero: held while it walks, turned to the point's facing
    /// at the end); with `wait`, the actions after it wait until it arrives (at most 20 s).
    Walk { who: Option<u32>, point: u32, wait: bool },
    /// A character the user added is put on point `point` of this world at once, facing the point's way (as MoveEntity).
    Place { id: u32, point: u32 },
    /// A character the user added or the hero (`who`) turns to face another or the hero (`at`).
    Face { who: Option<u32>, at: Option<u32> },
    /// One of the game's sound cues (its main sound bank, or sound bank `bank`, part 41), once: heard from point `at`
    /// of this world, or everywhere.
    Sound { cue: u32, at: Option<u32>, bank: Option<u32> },
    /// A looping sound (docs/EDITOR-ROADMAP.md part 41): cue `cue` of the main sound bank (or sound bank `bank`) kept
    /// sounding from point `at` (or everywhere) until a stop: refreshed every tick as the game keeps its keep-alive
    /// voices (SPEC-0031 Positional volume and pan, keep-alive), so a loop cue sounds on and a short one starts again
    /// as it ends. `on` false stops it, and a point's own looping sound of that cue until a loop starts it again.
    Loop { cue: u32, at: Option<u32>, bank: Option<u32>, on: bool },
    /// The music changes (part 41): to a disc music record's (`Tune::Key`, played as its world's, SPEC-0009
    /// Transitions), to none (`Tune::Off`: it fades out as the game's stop rows), or (None) back to the level's own (its
    /// zones' and its `music` line's, else its world's), for the rest of the visit.
    Music(Option<Tune>),
    /// One of the game's stingers, its short jingles (part 41; SPEC-0009 Effect and stinger index: clip resource
    /// 256 + n, 0 to 18), by its rules: one at a time, the music ducked under it.
    Sting(u32),
    /// The world's haze changes to this one (or to none) at once, for the rest of the visit.
    Haze(Haze),
    /// A model the user added moves to point `point` of this world (its place and turn) over `seconds` (0: at once),
    /// for the rest of the visit; with `wait`, the actions after it wait until it gets there.
    Move { id: u32, point: u32, seconds: f32, wait: bool },
    /// The camera rides along path `path` over `seconds`, `up` above it, facing along it (or at the hero, `look`, or
    /// at added thing `at`), as a keyed camera track (SPEC-0027 Scripted cameras); the actions after it wait until it
    /// ends.
    Ride { path: u32, seconds: f32, up: f32, look: bool, at: Option<u32> },
    /// Timer `name` starts (again) from `seconds` (`None`: it stops); `repeat` starts it again each time it runs out.
    /// An event set off by `timer NAME` runs as it runs out. Timers belong to the visit and stand while a text box is
    /// up.
    Timer { name: String, seconds: Option<f32>, repeat: bool },
    /// Value `name`, or the time left on timer `name`, shown on the screen as `label: value` (with ` / of` after it)
    /// at the top of the quest list for the rest of the visit (`label` None: taken off).
    /// `shown` (part 88): the quest list's line, the HUD's big score apart from it, or its lives.
    Counter { name: String, label: Option<String>, of: Option<i32>, shown: Shown },
    /// Added character `who` (`None`: the hero) plays its animation number `anim`, once or round (`looped`), held by
    /// the event meanwhile; `wait` holds the next actions until a once-through ends. `anim` None lets it go back to
    /// its own idle (and ends a loop).
    Anim { who: Option<u32>, anim: Clip, looped: bool, wait: bool },
    /// Boss fight `id` (a `boss` piece of this world) starts now, as the hero coming near starts it (one beaten stays
    /// beaten); like a warp, it ends the actions.
    Fight(u32),
    /// An added breakable breaks as a level script's Break breaks one (SPEC-0048 Level-script breakables): only when it
    /// stands whole and can be hit (state 1), with its pieces, its drop and its cue but no push; one waiting in a
    /// chain (`after`) is left alone.
    Break(u32),
    /// A spawner starts (as when the hero walks in), or (`on` false) stops bringing more.
    Spawn { id: u32, on: bool },
    /// A shop opens, or (`on` false) shuts: nothing in it can be bought.
    Shop { id: u32, on: bool },
    /// The screen fades out to a colour (`out`) or in from it over `seconds`, as the game's FadeScreenOut and
    /// FadeScreenIn (SPEC-0052 Screen effect: alpha 0 to 128 over max(1, trunc(seconds x 60)) ticks); with `wait`,
    /// the actions after it wait until it ends.
    Fade { out: bool, seconds: f32, colour: [u8; 3], wait: bool },
    /// The letterbox bars come in (`on`, held there until `letterbox off`) or go, over `seconds`, as the game's
    /// LetterBoxOn and LetterBoxOff (SPEC-0052: 32 of the 448 lines each); with `wait`, the actions after it wait for
    /// them.
    Letterbox { on: bool, seconds: f32, wait: bool },
    /// The camera shakes for `seconds` at `strength` (1 is the game's usual), as StartCameraShakeMode type 0
    /// (SPEC-0027 Camera shake).
    Shake { seconds: f32, strength: f32 },
    /// A hand-keyed camera track: the view through camera `keys[0].1`, then on through each next camera over its
    /// seconds (`keys[k].0`), passing the ones between without stopping, played as the game plays a keyed track
    /// (SPEC-0052); turned to the hero (`look`) or to added thing `at`. The actions after it wait until it ends.
    Track { keys: Vec<(f32, u32)>, look: bool, at: Option<u32> },
    /// The hero hurt as DamageHero hurts (SPEC-0030 row 169; part 34): the game's hit with no attacker, its cue and
    /// flinch and no floor (it can kill); `knock` also pushes him as an enemy's knockback (only with some damage),
    /// away from added thing or point `from`, or back from the way he faces.
    Hurt { n: u32, knock: f32, from: Option<u32> },
    /// The hero's health raised by `n`, to his most (`heal` alone fills health and magic).
    HealBy(u32),
    /// SetHeroStatus (SPEC-0057 Behavior 7): the hero's status `code` for `seconds` (-1: its own length; 0 ends it),
    /// through the hero's own method, so his immunities block it.
    Status { code: u8, seconds: i32 },
    /// SwitchHero(h, a, b) (SPEC-0053 3.2 and 3.3; part 47): a switch request to `hero` (0 Tor, 1 Roberta), none when
    /// he is played already; the swap mode and a dead partner refuse it as they refuse any. `effects` is the first
    /// flag (sound 0xB0 and the three swap effects), `fade` the second (the white fade out and back). The party's
    /// weapon-drawn flag clears either way.
    Switch { hero: u32, effects: bool, fade: bool },
    /// SetHeroSwapMode (SPEC-0053 3.1; part 47): 0 keeps Tor played, 1 Roberta, 2 lets the player switch both ways, 3
    /// refuses every switch (`SWAP_WORDS`; the game's mode 5 refuses as 3 does, and 4 is never written).
    Swap(u32),
    /// A Mote put into one of a hero's Mote words (part 47; SPEC-0021 Equipment slots: 0 armour, 1 shield, 2 weapon) as
    /// the Mote picker equips it (Second quick panel, steps 12 to 16): only when it is held, the shield word only with
    /// a shield and the weapon word only with a weapon; cue 0xA3, and the word's HUD panel shows. `mote` None empties
    /// the word (cue 0xA4 when it held one). `hero` None is the hero played.
    Equip { mote: Option<u32>, word: u8, hero: Option<u32> },
    /// A Mote's charge, its held count (part 47; SPEC-0021 Mote charge), changed by `n`: above 0 added as a script's
    /// give adds a count; below 0 used as an attack uses it (SPEC-0036 Mote charge use: using all that is left takes
    /// the Mote, and empties every word that holds it). `mote` names it; None is the one in the played hero's `word`.
    Charge { mote: Option<u32>, word: u8, n: i32 },
    /// KillCurrentHero (SPEC-0055 section 6): the hero dies as a script kills him (died events don't run).
    Kill,
    /// The hero's control given back (`true`) or taken: held where he stands, as GrabHeroControl holds him, until
    /// `control on` or he leaves the world.
    Control(bool),
    /// SetHeroStartPos (SPEC-0030 row 281): the hero's start pose becomes point `point`'s, where a deadly hazard with
    /// no point of its own brings him back. Nobody moves.
    Checkpoint(u32),
    /// The hero put on point `point` and falling from there (MoveHero, then StartHeroLongFall: an area's arrival from
    /// above, SPEC-0033 Behavior 9B; no fall hurts, SPEC-0057 Behavior 6).
    Drop(u32),
    /// A hazard switched on, or (`on` false) off.
    Hazard { id: u32, on: bool },
    /// A placed effect started (a `once` one played through again), or (`on` false) stopped: its particles live out
    /// their lives (docs/EDITOR-ROADMAP.md part 38; as StartEffect and StopEffect act on a placed record, SPEC-0030 section 2 rows 5 and 6).
    Effect { id: u32, on: bool },
    /// The HUD clock (SPEC-0023 section 31's timer; docs/EDITOR-ROADMAP.md part 39), as the game's ActivateTimer,
    /// StopTimer, StartTimer and DeactivateTimer act on it.
    Clock(ClockDo),
    /// A minigame started (the find and targets games set out again, the trial's clock ready at its gate, the wheel
    /// open, a delivery's item given), or (`on` false) stopped: its clock hidden, nothing won or lost.
    Game { id: u32, on: bool },
    /// The game's monster health bar (SPEC-0023 section 10) for added character `id` (None: taken off), with `name`
    /// over it (None: the character's own; the game shows the first 31 letters). It is armed again every tick while the
    /// character stands, so it stays up; once it falls the bar goes as the game's does at zero health (part 50; the
    /// action's words are this build's own).
    Bar { id: Option<u32>, name: Option<String> },
    /// The user's words on the screen for `seconds`, in the game's screen-message font and colour (SPEC-0030 row 97's
    /// DisplayScreenMessage: font 0, colour (160, 160, 90, 127)); `text` None takes the one shown off. One at a time: a
    /// new one replaces it.
    Message { text: Option<String>, seconds: f32 },
    /// Words in one of the HUD's six button-prompt slots, `PROMPT_BUTTONS[button]` (SPEC-0023 sections 30 and 33),
    /// shown with its icon for `seconds` (None: until `prompt BUTTON off` or the hero leaves the world); `text` None
    /// takes them off.
    Prompt { button: u8, text: Option<String>, seconds: Option<f32> },
    /// An added model's own disc clip (its object's recorded motion) or, `object`, a disc world's own placed object's
    /// clip (docs/EDITOR-ROADMAP.md part 45), set going as the game's scripts set their objects going (SPEC-0028
    /// section 7.1 Script states: PlayAnim, LoopAnim, SetObjToTime, StopAnim, InitObjOn); `wait` (with `play`) holds
    /// the next actions until it has played through. The action's words are this build's own.
    Animate { id: u32, object: bool, how: AnimDo, wait: bool },
    /// A mover (part 45; this build's own) started, stopped, or sent back the way it came; `wait` (with `start` or
    /// `back`) holds the next actions until it gets to the end it is going to.
    Mover { id: u32, go: MoverDo, wait: bool },
    /// A dig site's map given (part 48), as the game gives a treasure map (SPEC-0021 Treasure maps: cue 159, and the
    /// site's marker shows at once): dig `dig` of this world, or of world `world` (another of the user's).
    Map { world: Option<u32>, dig: u32 },
    /// Part 53: a push block put back where its line puts it (`home`), onto a point (as the game's move to locator
    /// puts its blocks, SPEC-0048), taken out of play (`off`: not drawn, met or pushed, as a block whose active word
    /// is 0) or put back in it (`on`).
    Block { id: u32, go: BlockDo },
    /// Part 53: a gate opened, shut, or (`toggle`) sent the other way; `wait` holds the next actions until it gets
    /// there.
    Gate { id: u32, go: GateDo, wait: bool },
    /// Part 53: a plate or hit switch set on or off, or (None) flipped.
    Flip { id: u32, on: Option<bool> },
    /// Part 53: a statue turned as Square turns it: by its step (`degrees` None), by `degrees`, or (`to`) round to
    /// face `degrees` from its line's facing, the short way; `wait` holds the next actions until the turn is over.
    Turn { id: u32, to: bool, degrees: Option<f32>, wait: bool },
    /// Part 53: a reaction set off (as a blow sets it off); `wait` holds the next actions until it is idle again.
    React { id: u32, wait: bool },
    /// The start of a block (part 35; this build's own, as the rest of these block words): the actions up to its
    /// own `else` or `end` run only when all these tests hold, and those between its `else` and `end` when they don't.
    If(Vec<Test>),
    /// An `if` block's other branch.
    Else,
    /// The end of an `if`, `repeat` or `meanwhile` block.
    End,
    /// The actions up to `end`, run `n` times over.
    Repeat(u32),
    /// The actions up to `end` run on their own beside the rest, which goes on at once: their waits hold only them.
    Meanwhile,
    /// An area exit (docs/EDITOR-ROADMAP.md part 51): the trip to point `point` of world `pack` (0 its start) with the
    /// game's fades, as a door's (a 6-frame fade-out to black, a moment dark, a 5-frame fade-in; SPEC-0026 Loading
    /// screen and transition fades); like `go`, it ends the actions.
    Exit { pack: u32, point: u32 },
    /// The credits roll as the game's finale rolls them (SPEC-0026 Credits, from play: no button skips it, and its end
    /// goes back to the title), with the campaign's own lines (part 51).
    Credits,
    /// The land's own door `door` (docs/EDITOR-ROADMAP.md part 59; a world built on a disc world's land): the hero
    /// takes it as the game takes him through that door of the land (SPEC-0006 Doors: the land's door rule, its own
    /// script's or the default, with the story's flags); like `go`, a trip ends the actions.
    LandDoor { door: u32 },
    /// `home ID [wait]` (part 62): added character ID walks back to its place, facing its way, and goes back to its own
    /// ways (a path it walks, its own wander, or standing); `wait`: the event waits till it is there.
    Home { who: u32, wait: bool },
    /// `mode ID on|off` (part 87; this build's own): mode piece `id` takes over the camera and the controls (another
    /// mode on is given back first), or (`on` false) gives them back.
    Mode { id: u32, on: bool },
    /// `random NAME MIN MAX` (part 88; this build's own): value `name` is set to a whole number from `lo` to `hi`, each
    /// as likely.
    Random { name: String, lo: i32, hi: i32 },
    /// `choose` (part 88): the actions up to its `end` are split at each `or`, and one of the parts, each as likely,
    /// runs.
    Choose,
    /// `or`: in a `choose`, where one part ends and the next begins.
    Or,
    /// Never written in a level (the runner's own mark, this build's multiplayer): the hero actions after it (heal,
    /// hurt, status, kill, drop) act on player N's hero, 0 being player 1's; put before the actions of an event a
    /// player set off by walking (the multiplayer sweep, 2026-12-16: they all fell on player 1).
    Player(u8),
    /// `pick LIST` (part 88): list piece `LIST` picks one of its pieces again, each as likely; until the next pick,
    /// actions and tests that name the list mean that piece.
    Pick(u32),
    /// `best NAME` (part 88): value `name` is kept as this world's best for it, in the saved game, when it is above the
    /// best kept (or none is kept yet).
    Best(String),
    /// `mode ID win`, `mode ID lose` (part 91): mode piece `id`, while it is on, ends won or lost: its score's best kept,
    /// the prizes its score reaches given, and its end screen up (the score, the best, a retry).
    Finish { id: u32, won: bool },
    /// `spawn PIECE [at X Y Z|at THING|at hero] [for SECONDS] [as LIST] [fall|bounce|chase|flee|follow WAY ...] [speed
    /// SPEED]` (part 89; this build's own, for minigames): a copy of an added thing or an effect comes, for a time,
    /// moving by a rule (`SpawnCopy`). A bare `spawn ID` is `Spawn`: a spawner starts, and an added thing or effect is
    /// copied where it stands, for good.
    SpawnCopy(SpawnCopy),
    /// `despawn ID|all` (part 89): a thing spawned goes; an added thing's or effect's id: every copy of it; `all`
    /// (None): every thing spawned.
    Despawn(Option<u32>),
}

/// A spawn of a copy (part 89; this build's own, for minigames): of added thing or effect `id`, at a place (`at`;
/// None: where the piece stands), for `seconds` (None: until a `despawn`), joining list `list` (`as LIST`: one of its
/// pieces while it stands, and its pick), moved by a rule (`moves`; None: it stands, a character acting as the piece
/// does).
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnCopy {
    pub id: u32,
    pub at: Option<SpawnAt>,
    pub seconds: Option<f32>,
    pub list: Option<u32>,
    pub moves: Option<Moves>,
}

/// Where a copy comes (part 89): a place in the world, where a piece of the level is now (a point, an added thing or
/// a copy, an effect), or the hero's feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpawnAt {
    Place([f32; 3]),
    Piece(u32),
    Hero,
}

/// A copy's mover by rule (part 89; spawned.rs moves it): the rule, and its speed in units a second.
#[derive(Clone, Debug, PartialEq)]
pub struct Moves {
    pub rule: MoveRule,
    pub speed: f32,
}

/// The movers by rule (part 89): `fall` (with gravity, no faster than its speed, landing on the ground), `bounce`
/// (falls and leaves the ground again at its speed each time it lands), `follow` (through a path's points, round
/// again if the path loops, or through points, stopping at the last), `chase` (straight at the hero along the ground)
/// and `flee` (away from him while he is within 12, along the ground).
#[derive(Clone, Debug, PartialEq)]
pub enum MoveRule {
    Fall,
    Bounce,
    Follow(Vec<u32>),
    Chase,
    Flee,
}

impl MoveRule {
    /// Its word on a spawn's line.
    pub fn word(&self) -> &'static str {
        match self {
            MoveRule::Fall => "fall",
            MoveRule::Bounce => "bounce",
            MoveRule::Follow(_) => "follow",
            MoveRule::Chase => "chase",
            MoveRule::Flee => "flee",
        }
    }

    /// Its speed when the line gives none (units a second; this build's own).
    pub fn speed(&self) -> f32 {
        match self {
            MoveRule::Fall => 15.0,
            MoveRule::Bounce => 10.0,
            MoveRule::Follow(_) => 3.0,
            MoveRule::Chase => 4.0,
            MoveRule::Flee => 5.0,
        }
    }
}

/// The movers' words (part 89), a copy's lifetime and a mover's speed.
pub const MOVE_WORDS: [&str; 5] = ["fall", "bounce", "follow", "chase", "flee"];
/// The pieces a spawn copies (`piece_word`'s words), and those a copy may come at.
pub const SPAWNABLE: [&str; 5] = ["model", "character", "item", "scenery", "effect"];
pub const SPAWN_PLACES: [&str; 7] = ["point", "model", "character", "item", "scenery", "effect", "block"];
pub const SPAWN_SECONDS: (f32, f32) = (0.1, 600.0);
pub const MOVE_SPEEDS: (f32, f32) = (0.1, 100.0);

/// Where a `counter` shows its value (part 88): a line at the top of the quest list (`List`, the default), the HUD's
/// score, big at the top of the screen and apart from the quest list (`Score`), or the HUD's lives (`Lives`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shown {
    #[default]
    List,
    Score,
    Lives,
}

impl Shown {
    /// Its word after the counter's label (none for the quest list's).
    pub fn word(self) -> &'static str {
        match self {
            Shown::List => "",
            Shown::Score => "score",
            Shown::Lives => "lives",
        }
    }
}

/// What an `animate` action does to an object's clip (SPEC-0028 section 7.1 Script states; the words are this
/// build's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnimDo {
    /// PlayAnim: once through at a speed (below 0: backwards from its end), then held finished.
    Play(f32),
    /// LoopAnim: round and round at a speed.
    Loop(f32),
    /// SetObjToTime: held at a time in seconds (at or past its end: finished there).
    Time(f32),
    /// StopAnim: held where it is.
    Stop,
    /// InitObjOn: held at its first key (`First`) or at its end (`Last`).
    First,
    Last,
}

/// The most an `animate` speed may be either way (1 is the clip's own pace).
pub const ANIM_SPEED_MOST: f32 = 10.0;

/// What a `mover` action does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoverDo {
    /// It runs on (a `once` one toward its end).
    Start,
    /// It stops where it is.
    Stop,
    /// It goes back the way it came (a `once` one toward its start).
    Back,
}

/// What a `block` action does to a push block (part 53).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockDo {
    Home,
    To(u32),
    Off,
    On,
}

/// What a `gate` action does to a gate (part 53).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateDo {
    Open,
    Shut,
    Toggle,
}

/// What a `clock` action does to the HUD clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockDo {
    /// Shown and counting up from 0, to `limit` seconds if given (ActivateTimer(0, limit, up); no limit: -1).
    Up(Option<u32>),
    /// Shown and counting down from `s` seconds to 0 (ActivateTimer(s, 0, down)).
    Down(u32),
    /// Held where it is (StopTimer), still shown.
    Stop,
    /// Running again (StartTimer).
    Go,
    /// Hidden (DeactivateTimer).
    Off,
    /// Its text's colour word (SetTimerColor, SPEC-0023 section 31; part 50): red, green and blue, 128 the text's own
    /// brightness (the clock starts at 128 128 128).
    Colour([u8; 3]),
}

impl Action {
    /// Whether the action opens a block that an `end` closes (`if`, `repeat` or `meanwhile`).
    pub fn opens(&self) -> bool {
        matches!(self, Action::If(_) | Action::Repeat(_) | Action::Meanwhile | Action::Choose)
    }
}

/// Music the level chooses (part 41): a disc world's music record, by its key (`--level-catalog music`), or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tune {
    Key(i32),
    /// No music: the bank fades out as the game's stop rows fade it (SPEC-0009 Transitions: 3.6 s), the streams with it.
    Off,
}

/// A tune as the file writes it: its key, or `off`.
pub fn tune_text(t: Tune) -> String {
    match t {
        Tune::Key(k) => k.to_string(),
        Tune::Off => "off".into(),
    }
}

fn read_tune(c: &mut Cursor) -> Result<Tune, String> {
    if c.peek_bare() == Some("off") {
        c.at += 1;
        return Ok(Tune::Off);
    }
    Ok(Tune::Key(c.number("the music (a music record's key: --level-catalog music; or off)")?))
}

/// The game's sound banks a level's sounds can come from (SPEC-0031: the sound blocks, 347 to 490; the music banks
/// 10 to 143 hold instruments, not sounds), and the main one, the sound manager's main slot's (SPEC-0031 Sound slots
/// and their blocks).
pub const SOUND_BANKS: (u32, u32) = (347, 490);
pub const MAIN_BANK: u32 = 347;
/// The game's stingers: indices 0 to 18 play (SPEC-0009 Effect and stinger index; 19 and above are refused).
pub const STINGS: u32 = 19;

/// What a sound bank holds (SPEC-0031 Block families): the main bank, a hero's voice, a creature's, an area's, a
/// shield's, a sword's, a wand's or a power's.
pub fn bank_family(bank: u32) -> &'static str {
    match bank {
        347 => "the main bank: footsteps, landings, the world's, the items' and the screens' sounds",
        348 => "Tor's voice",
        349 => "Roberta's voice",
        350..=394 => "a creature's sounds: attacks, dying, idle and walk loops",
        395..=454 => "an area's sounds: torches, wind, creeks and waterfalls",
        455 => "the magic shield",
        456..=460 => "a shield",
        461..=468 => "a sword",
        469..=476 => "a wand",
        477..=490 => "a power",
        _ => "not a sound bank",
    }
}

/// ` bank B` when a sound names one.
fn bank_text(bank: Option<u32>) -> String {
    bank.map_or(String::new(), |b| format!(" bank {b}"))
}

/// `bank B` if it comes next.
fn read_bank(c: &mut Cursor) -> Result<Option<u32>, String> {
    if c.peek_bare() != Some("bank") {
        return Ok(None);
    }
    c.at += 1;
    let b: u32 = c.number("the sound bank (--level-catalog sound lists them)")?;
    if !(SOUND_BANKS.0..=SOUND_BANKS.1).contains(&b) {
        return Err(format!("the sound banks are {} to {} (--level-catalog bank)", SOUND_BANKS.0, SOUND_BANKS.1));
    }
    Ok(Some(b))
}

/// The user's own names for the game's sounds (part 41; this build's own file, kept beside the levels): its first
/// line `SOUND_NAMES_HEADER`, then one line a named sound, `sound BANK CUE "NAME"`. Lines it can't read are passed
/// over; a sound named twice keeps its last name.
pub const SOUND_NAMES_HEADER: &str = "neo-rs sounds 1";

pub fn read_sound_names(text: &str) -> BTreeMap<(u32, u32), String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let Ok(w) = words(line) else { continue };
        let mut c = Cursor { words: w, at: 0 };
        if c.peek_bare() != Some("sound") {
            continue;
        }
        c.at += 1;
        let read = |c: &mut Cursor| -> Result<(u32, u32, String), String> { Ok((c.number("the bank")?, c.number("the cue")?, c.quoted("the name")?)) };
        if let Ok((bank, cue, name)) = read(&mut c) {
            let name = name.trim().to_string();
            if c.end().is_ok() && (SOUND_BANKS.0..=SOUND_BANKS.1).contains(&bank) && !name.is_empty() {
                out.insert((bank, cue), name);
            }
        }
    }
    out
}

pub fn sound_names_text(names: &BTreeMap<(u32, u32), String>) -> String {
    let mut s = format!("{SOUND_NAMES_HEADER}\n");
    for ((bank, cue), name) in names {
        let _ = writeln!(s, "sound {bank} {cue} {}", quote(name));
    }
    s
}

/// The user's own notes on the story flags and on the levels' values (part 49's flag browser; this build's own file,
/// kept beside the levels as the sound names are): its first line `FLAG_NOTES_HEADER`, then one line a note,
/// `flag N "NOTE"` or `value NAME "NOTE"`. Lines it can't read are passed over; a note given twice keeps its last.
pub const FLAG_NOTES_HEADER: &str = "neo-rs flags 1";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlagNotes {
    pub flags: BTreeMap<u32, String>,
    pub values: BTreeMap<String, String>,
}

pub fn read_flag_notes(text: &str) -> FlagNotes {
    let mut out = FlagNotes::default();
    for line in text.lines() {
        let Ok(w) = words(line) else { continue };
        let mut c = Cursor { words: w, at: 0 };
        match c.peek_bare() {
            Some("flag") => {
                c.at += 1;
                if let (Ok(n), Ok(note)) = (c.number::<u32>("the flag"), c.quoted("the note")) {
                    if c.end().is_ok() && !note.trim().is_empty() {
                        out.flags.insert(n, note.trim().to_string());
                    }
                }
            }
            Some("value") => {
                c.at += 1;
                if let (Ok(name), Ok(note)) = (value_name(&mut c), c.quoted("the note")) {
                    if c.end().is_ok() && !note.trim().is_empty() {
                        out.values.insert(name, note.trim().to_string());
                    }
                }
            }
            _ => {}
        }
    }
    out
}

pub fn flag_notes_text(notes: &FlagNotes) -> String {
    let mut s = format!("{FLAG_NOTES_HEADER}\n");
    for (n, note) in &notes.flags {
        let _ = writeln!(s, "flag {n} {}", quote(note));
    }
    for (name, note) in &notes.values {
        let _ = writeln!(s, "value {name} {}", quote(note));
    }
    s
}

/// What a level does with each story flag and each value it names (part 49's flag browser), a few words a use:
/// "event 4 sets it on", "talk 6 tests it", "quest 9 step 2 gives it".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uses {
    pub flags: BTreeMap<u32, Vec<String>>,
    pub values: BTreeMap<String, Vec<String>>,
}

impl Uses {
    fn flag(&mut self, f: u32, what: String) {
        let v = self.flags.entry(f).or_default();
        if !v.contains(&what) {
            v.push(what);
        }
    }

    fn value(&mut self, name: &str, what: String) {
        let v = self.values.entry(name.to_string()).or_default();
        if !v.contains(&what) {
            v.push(what);
        }
    }

    fn test(&mut self, who: &str, t: &Test) {
        match t {
            Test::Flag { flag, on } => self.flag(*flag, format!("{who} tests it {}", if *on { "on" } else { "off" })),
            Test::Value { name, .. } => self.value(name, format!("{who} tests it")),
            Test::Best { name, .. } => self.value(name, format!("{who} tests its best")),
            _ => {}
        }
    }

    fn action(&mut self, who: &str, a: &Action) {
        match a {
            Action::Flag { flag, on } => self.flag(*flag, format!("{who} {}", if *on { "sets it on" } else { "clears it" })),
            Action::Set { name, .. } => self.value(name, format!("{who} sets it")),
            Action::Add { name, .. } => self.value(name, format!("{who} adds to it")),
            Action::Counter { name, .. } => self.value(name, format!("{who} shows it as a counter")),
            Action::Random { name, .. } => self.value(name, format!("{who} sets it at random")),
            Action::Best(name) => self.value(name, format!("{who} keeps its best")),
            Action::If(tests) => tests.iter().for_each(|t| self.test(who, t)),
            Action::Text(t) | Action::Say { text: t, .. } | Action::Quest { text: t, .. } => self.shown(who, t),
            _ => {}
        }
    }

    fn shown(&mut self, who: &str, text: &str) {
        for name in text.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|(n, _)| n) {
            if value_name_ok(name) && !TEXT_NAMES.contains(&name) {
                self.value(name, format!("{who} shows it"));
            }
        }
    }

    fn prizes(&mut self, who: &str, prizes: &[Prize]) {
        for p in prizes {
            if let Prize::Flag(f) = p {
                self.flag(*f, format!("{who} gives it"));
            }
        }
    }
}

impl Edits {
    /// The story flags and values the level's events, talks and quests use, and how.
    pub fn uses(&self) -> Uses {
        let mut u = Uses::default();
        for (&id, p) in &self.pieces {
            match p {
                Piece::Event(e) => {
                    let who = format!("event {id}");
                    e.tests.iter().for_each(|t| u.test(&who, t));
                    e.actions.iter().for_each(|a| u.action(&who, a));
                }
                Piece::Talk(t) => {
                    let who = format!("talk {id}");
                    t.tests.iter().for_each(|x| u.test(&who, x));
                    for node in t.nodes.values() {
                        u.shown(&who, &node.text);
                        node.actions.iter().for_each(|a| u.action(&who, a));
                    }
                }
                Piece::Quest(q) => {
                    u.prizes(&format!("quest {id}"), &q.rewards);
                    u.shown(&format!("quest {id}"), &q.about);
                    for (n, s) in &q.steps {
                        let who = format!("quest {id} step {n}");
                        u.prizes(&who, &s.rewards);
                        u.shown(&who, &s.text);
                    }
                }
                _ => {}
            }
        }
        u
    }
}

impl Edits {
    /// The sound banks the level's sounds name (part 41: its points', its falls' and its actions'), each once: the
    /// game holds them in sound slots while the world is up.
    pub fn sound_banks(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for p in self.pieces.values() {
            let actions: Vec<&Action> = match p {
                Piece::Point(Point { sound: Some(s), .. }) | Piece::Fall(Fall { sound: Some(s), .. }) => {
                    out.extend(s.bank);
                    continue;
                }
                Piece::Event(e) => e.actions.iter().collect(),
                Piece::Talk(t) => t.nodes.values().flat_map(|n| n.actions.iter()).collect(),
                _ => continue,
            };
            out.extend(actions.into_iter().filter_map(|a| match a {
                Action::Sound { bank, .. } | Action::Loop { bank, .. } => *bank,
                _ => None,
            }));
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// The animation an `anim` action plays: one of the character's (or the hero's) own by number, one by a name the
/// level gives it (an `animname` line), or none (`stop`: back to its own idle).
#[derive(Clone, Debug, PartialEq)]
pub enum Clip {
    Stop,
    Number(u32),
    Named(String),
}

impl Clip {
    /// The animation's number: its own, or the one its name stands for (`names`, an `Edits::anim_names`); None for
    /// `stop` or a name the level doesn't give.
    pub fn number(&self, names: &BTreeMap<(Option<u32>, String), u32>, who: Option<u32>) -> Option<u32> {
        match self {
            Clip::Stop => None,
            Clip::Number(n) => Some(*n),
            Clip::Named(name) => names.get(&(who, name.clone())).copied(),
        }
    }

    /// As written: the number, the name or `stop`.
    pub fn word(&self) -> String {
        match self {
            Clip::Stop => "stop".into(),
            Clip::Number(n) => n.to_string(),
            Clip::Named(name) => name.clone(),
        }
    }
}

/// How long a fade or the letterbox bars may take, in seconds.
pub const FADE_SECONDS: (f32, f32) = (0.0, 60.0);
/// A fade's or the bars' seconds when the line doesn't say.
pub const FADE_DEFAULT: f32 = 0.5;
/// How long a shake may last, and how strong it may be.
pub const SHAKE_SECONDS: (f32, f32) = (0.1, 30.0);
pub const SHAKE_STRENGTH: (f32, f32) = (0.1, 10.0);

/// How high a `ride` camera goes above its path when the file doesn't say.
pub const RIDE_UP: f32 = 2.0;

/// How many movies the game's table names (SPEC-0026 Movie name table).
pub const MOVIES: u32 = 92;

/// An event: when it is set off and its tests hold, its actions run in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub trigger: Trigger,
    /// The area (for `Trigger::Area`: a box or a cylinder); for the others, `place.at` is where the editor shows it.
    pub shape: Shape,
    pub place: Place,
    pub once: Once,
    pub tests: Vec<Test>,
    pub actions: Vec<Action>,
}

/// A conversation with a character (docs/EDITOR-ROADMAP.md part 27; this build's own, the game's own talks are its
/// level scripts): Square on the character, while the tests hold, starts it at its first node, in place of what the
/// character would say. `place.at` is where the editor shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk {
    pub who: TalkWho,
    pub place: Place,
    pub once: Once,
    pub tests: Vec<Test>,
    /// The nodes by their numbers (from 1); the first is the lowest.
    pub nodes: BTreeMap<u32, Node>,
}

/// Whom a conversation is with.
#[derive(Clone, Debug, PartialEq)]
pub enum TalkWho {
    /// An added character, by its id.
    Added(u32),
    /// One of a disc world's own townsfolk, by its name.
    Town(String),
}

/// One line of a conversation: who says it, the text (empty: no box, its actions only), the gestures played with it,
/// where it goes next, and actions run once it has been read.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub speaker: Speaker,
    pub text: String,
    /// The character's body emote (SPEC-0022 kind 0x10: an animation id and a row of table 7, with its voice clip).
    pub emote: Option<u32>,
    /// The hero's body emote (kind 0x17: an animation id and a row of table 8).
    pub hero_emote: Option<u32>,
    pub next: NodeNext,
    pub actions: Vec<Action>,
}

/// Who says a node's line.
#[derive(Clone, Debug, PartialEq)]
pub enum Speaker {
    /// No name over the box.
    None,
    /// The hero being played, in his or her colour (SPEC-0022 Speaker name and colour, rule 5).
    Hero,
    /// A name of the user's (the character talked to's colour).
    Named(String),
}

/// Where a conversation goes after a node.
#[derive(Clone, Debug, PartialEq)]
pub enum NodeNext {
    /// It ends.
    End,
    /// On to node N.
    Then(u32),
    /// The player chooses: two choices on the game's own question prompt (SPEC-0022 G7: the first on Circle, the
    /// second on Triangle, with these labels), three or four in a list of this build's own (the stick moves the
    /// pointer, Square picks). Each goes to its node (0 ends).
    Ask(Vec<(String, u32)>),
}

/// The most choices a node asks.
pub const MOST_CHOICES: usize = 4;

/// A user's quest (docs/EDITOR-ROADMAP.md part 49; this build's own: the game's own quests are the rows of its quest
/// table, SPEC-0049 Quest rows): the name its actions and tests give (the `quest`, `step` and `done` actions, the
/// `quest` and `step` tests), whether it is a side quest, a line about it, its steps by number (from 1, done in
/// order), and what finishing it gives. Once started it is listed in the game's journal as the game lists its own
/// quests (SPEC-0035 section 14.3: a main quest's row gold, a side quest's grey) and its step's marker shows on the
/// map page (SPEC-0051's quest icons). `place.at` is where the editor shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct UserQuest {
    pub name: String,
    pub side: bool,
    pub about: String,
    pub rewards: Vec<Prize>,
    pub place: Place,
    pub steps: BTreeMap<u32, QuestStep>,
}

/// A step of a user's quest: what the hero is to do (shown in the journal and the quest list on the screen), the
/// piece of the level it points to (its marker on the map), and what passing it gives. `world` (part 124, a quest
/// across worlds; `in WORLD` on its line) is the world the step is done in when it isn't this level's: its marker is
/// then a piece of that world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestStep {
    pub text: String,
    pub marker: Option<u32>,
    pub rewards: Vec<Prize>,
    pub world: Option<u32>,
}

/// What passing a quest's step, or finishing the quest, gives: NeoPoints, some of an item, or a story flag set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prize {
    Money(u32),
    Item { id: u32, n: u32 },
    Flag(u32),
}

/// The highest number a quest's step has.
pub const QUEST_STEPS: u32 = 99;

impl UserQuest {
    /// The step after step `n` (0: the first), if there is one.
    pub fn step_after(&self, n: u32) -> Option<u32> {
        self.steps.range(n + 1..).next().map(|(k, _)| *k)
    }

    /// Where a quest stands as a step test reads it, for a quest at step `at` (0 not started) or done: its last
    /// step's number and one more once done (1 for a quest with no steps).
    pub fn done_step(&self) -> u32 {
        self.steps.keys().next_back().map_or(1, |k| k + 1)
    }

    /// The prizes of the steps from `from` up to (not taking in) `to`: the steps passed going from one to the other.
    pub fn passed(&self, from: u32, to: u32) -> Vec<Prize> {
        if to <= from {
            return Vec::new();
        }
        self.steps.range(from.max(1)..to).flat_map(|(_, s)| s.rewards.iter().copied()).collect()
    }
}

/// An entry point: where a `go` action puts the hero, facing along its turn. It can also be a looping sound's place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub place: Place,
    pub sound: Option<PointSound>,
}

/// A looping sound at a point, played as the game plays its placed sound emitters (SPEC-0031 Placed sound emitters):
/// cue `cue` of the area sound bank the world's music brings (or of sound bank `bank`, part 41), heard within
/// `radius` (full volume within `inner`), at `volume` times the default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointSound {
    pub cue: u32,
    pub bank: Option<u32>,
    pub radius: f32,
    pub inner: f32,
    pub volume: f32,
}

/// A point's sound as the file writes it after `sound`: `CUE [bank B] radius R [inner R0] [volume V]`.
pub fn point_sound_text(s: &PointSound) -> String {
    let mut t = format!("{}{} radius {}", s.cue, bank_text(s.bank), s.radius);
    if s.inner > 0.0 {
        t.push_str(&format!(" inner {}", s.inner));
    }
    if s.volume != 1.0 {
        t.push_str(&format!(" volume {}", s.volume));
    }
    t
}

fn read_point_sound(c: &mut Cursor) -> Result<PointSound, String> {
    let cue = c.number("the sound's cue")?;
    let bank = read_bank(c)?;
    let mut s = PointSound { cue, bank, radius: 0.0, inner: 0.0, volume: 1.0 };
    loop {
        match c.peek_bare() {
            Some("radius") => {
                c.at += 1;
                s.radius = c.float("the radius")?;
            }
            Some("inner") => {
                c.at += 1;
                s.inner = c.float("the inner radius")?;
            }
            Some("volume") => {
                c.at += 1;
                s.volume = c.float("the volume")?;
            }
            _ => break,
        }
    }
    if !(s.radius > 0.0 && s.radius <= 10_000.0) {
        return Err("a point's sound needs a radius (radius R, more than 0)".into());
    }
    if !(0.0..=s.radius).contains(&s.inner) {
        return Err("a sound's inner radius is 0 to its radius".into());
    }
    if !(0.0..=4.0).contains(&s.volume) {
        return Err("a sound's volume is 0 to 4".into());
    }
    Ok(s)
}

/// A point's sound typed as the file has it after `sound` (empty: none).
pub fn point_sound_from_text(t: &str) -> Result<Option<PointSound>, String> {
    if t.trim().is_empty() {
        return Ok(None);
    }
    let mut c = Cursor { words: words(t)?, at: 0 };
    let s = read_point_sound(&mut c)?;
    c.end()?;
    Ok(Some(s))
}

/// A walking path: a strip of ground `width` across in one of `PATH_LOOKS`, laid along a smooth curve through its
/// points (in the frame of `place`, so the handles move, turn and size it as one), its end joined to its start when
/// `closed`. Added characters can walk along it (`Added::walks`).
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub place: Place,
    pub points: Vec<[f32; 3]>,
    pub look: u32,
    pub width: f32,
    pub closed: bool,
}

/// The looks a path can have (this build's own: a strip of ground in these colours and patterns).
pub const PATH_LOOKS: [&str; 8] = ["dirt", "gravel", "sand", "stone", "cobbles", "planks", "grass", "snow"];
/// A path's width, and how many points it may have.
pub const PATH_WIDTH: (f32, f32) = (0.25, 40.0);
pub const PATH_POINTS: usize = 64;

/// One user-made piece of a level, by id.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Added(Added),
    Solid(Solid),
    Event(Event),
    Point(Point),
    Path(Path),
    Save(SavePoint),
    Door(Door),
    Chest(Chest),
    Breakable(Breakable),
    Hill(Hill),
    Water(Water),
    Camera(Camera),
    Cut(Cut),
    Boss(Boss),
    Lamp(Lamp),
    HazeZone(HazeZone),
    LightZone(LightZone),
    Fall(Fall),
    Paint(Paint),
    Talk(Talk),
    Spawner(Spawner),
    Shop(Shop),
    Hazard(Hazard),
    Plants(Plants),
    Effect(Effect),
    Game(Game),
    MusicZone(MusicZone),
    Climb(Climb),
    Mover(Mover),
    Quest(UserQuest),
    Dig(Dig),
    Book(BookStation),
    Sign(Sign),
    MapIcon(MapIcon),
    Puzzle(Puzzle),
    Mode(Mode),
    List(PieceList),
}

/// A list of the level's pieces (part 88; this build's own, for minigames): it picks one of `members` at random when
/// the hero comes into the world and at each `pick LIST`, and an action or test that names the list means the piece
/// it has picked (a trigger names a piece itself). Its place is only where the editor shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct PieceList {
    pub place: Place,
    pub members: Vec<u32>,
}

/// The most pieces a list holds.
pub const LIST_MOST: usize = 64;

impl Piece {
    /// Where it stands.
    pub fn place(&self) -> Place {
        *match self {
            Piece::Added(x) => &x.place,
            Piece::Solid(x) => &x.place,
            Piece::Event(x) => &x.place,
            Piece::Point(x) => &x.place,
            Piece::Path(x) => &x.place,
            Piece::Save(x) => &x.place,
            Piece::Door(x) => &x.place,
            Piece::Chest(x) => &x.place,
            Piece::Breakable(x) => &x.place,
            Piece::Hill(x) => &x.place,
            Piece::Water(x) => &x.place,
            Piece::Camera(x) => &x.place,
            Piece::Cut(x) => &x.place,
            Piece::Boss(x) => &x.place,
            Piece::Lamp(x) => &x.place,
            Piece::HazeZone(x) => &x.place,
            Piece::LightZone(x) => &x.place,
            Piece::Fall(x) => &x.place,
            Piece::Paint(x) => &x.place,
            Piece::Talk(x) => &x.place,
            Piece::Spawner(x) => &x.place,
            Piece::Shop(x) => &x.place,
            Piece::Hazard(x) => &x.place,
            Piece::Plants(x) => &x.place,
            Piece::Effect(x) => &x.place,
            Piece::Game(x) => &x.place,
            Piece::MusicZone(x) => &x.place,
            Piece::Climb(x) => &x.place,
            Piece::Mover(x) => &x.place,
            Piece::Quest(x) => &x.place,
            Piece::Dig(x) => &x.place,
            Piece::Book(x) => &x.place,
            Piece::Sign(x) => &x.place,
            Piece::MapIcon(x) => &x.place,
            Piece::Puzzle(x) => &x.place,
            Piece::Mode(x) => &x.place,
            Piece::List(x) => &x.place,
        }
    }

    pub fn place_mut(&mut self) -> &mut Place {
        match self {
            Piece::Added(x) => &mut x.place,
            Piece::Solid(x) => &mut x.place,
            Piece::Event(x) => &mut x.place,
            Piece::Point(x) => &mut x.place,
            Piece::Path(x) => &mut x.place,
            Piece::Save(x) => &mut x.place,
            Piece::Door(x) => &mut x.place,
            Piece::Chest(x) => &mut x.place,
            Piece::Breakable(x) => &mut x.place,
            Piece::Hill(x) => &mut x.place,
            Piece::Water(x) => &mut x.place,
            Piece::Camera(x) => &mut x.place,
            Piece::Cut(x) => &mut x.place,
            Piece::Boss(x) => &mut x.place,
            Piece::Lamp(x) => &mut x.place,
            Piece::HazeZone(x) => &mut x.place,
            Piece::LightZone(x) => &mut x.place,
            Piece::Fall(x) => &mut x.place,
            Piece::Paint(x) => &mut x.place,
            Piece::Talk(x) => &mut x.place,
            Piece::Spawner(x) => &mut x.place,
            Piece::Shop(x) => &mut x.place,
            Piece::Hazard(x) => &mut x.place,
            Piece::Plants(x) => &mut x.place,
            Piece::Effect(x) => &mut x.place,
            Piece::Game(x) => &mut x.place,
            Piece::MusicZone(x) => &mut x.place,
            Piece::Climb(x) => &mut x.place,
            Piece::Mover(x) => &mut x.place,
            Piece::Quest(x) => &mut x.place,
            Piece::Dig(x) => &mut x.place,
            Piece::Book(x) => &mut x.place,
            Piece::Sign(x) => &mut x.place,
            Piece::MapIcon(x) => &mut x.place,
            Piece::Puzzle(x) => &mut x.place,
            Piece::Mode(x) => &mut x.place,
            Piece::List(x) => &mut x.place,
        }
    }
}

/// A save point as the game's own (SPEC-0025 Save points): its glow, the "Save Game" prompt within 5 units, and Square
/// opens the save screen and makes it the restart point. A world takes at most 8, its own counted first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavePoint {
    pub place: Place,
}

/// A door: a rectangle `size[0]` wide and `size[1]` high standing on its place, facing along its turn (the side the
/// hero comes from). While the hero stands in it the game's door prompt shows ("Enter", or "Exit" when `exit`); on
/// Square the screen fades out, the hero is taken where `to` says (a `go` or `warp` action) and the screen fades in.
#[derive(Clone, Debug, PartialEq)]
pub struct Door {
    pub place: Place,
    pub to: Action,
    pub exit: bool,
    /// An area exit (part 51): the trip starts as the hero walks into it, with no prompt and no Square (SPEC-0006 Doors,
    /// step 5: a door whose callback has context 0 starts on contact).
    pub touch: bool,
}

/// An icon on a user's world's map page (docs/EDITOR-ROADMAP.md part 51): the art of the game's map icon kind `kind` (0
/// main quest, 1 side quest, 2 treasure spot; SPEC-0051 section 4) at its place's x and z, its label drawn over it while
/// the page's cursor is on it.
#[derive(Clone, Debug, PartialEq)]
pub struct MapIcon {
    pub place: Place,
    pub kind: u8,
    pub label: String,
}

/// A map icon's kinds by their words (SPEC-0051 section 4's marker kinds 0, 1 and 2).
pub const MAP_ICON_WORDS: [&str; 3] = ["main", "side", "treasure"];

/// A map icon's kind word and quoted label.
fn read_map_icon(c: &mut Cursor) -> Result<(u8, String), String> {
    let w = c.bare("main, side or treasure")?;
    let Some(kind) = MAP_ICON_WORDS.iter().position(|k| *k == w) else {
        return Err(format!("a map icon is main, side or treasure, not \"{w}\""));
    };
    let label = c.quoted("the icon's label")?;
    if label.contains('\n') {
        return Err("a map icon's label is one line".into());
    }
    Ok((kind as u8, label))
}

/// A chest: it looks like chest `group` (a script group) of world `pack` on the disc and opens as the game's own
/// chests open (SPEC-0048 Lock chests: the "Open" prompt, Square, the lid, the hero's animation), once in the saved
/// game, giving its reward. With a `key` (an item id above 0) it is locked as LockChest locks the game's chests (Press
/// rule, step 4): Square opens it only when the hero carries the key, which is taken (all of it); otherwise it sets
/// off the `locked` events naming it. A chest copied from one of the disc's element-sealed chests (script group kind
/// 2) keeps its seal: it opens when the hero's blade breaks the seal with the matching Mote (SPEC-0048 Element gate).
/// Its `shot` is the view the open cuts to (SPEC-0048 Lock chests, steps 5 and 7: camera 0 at the open, camera 1
/// before the normal camera returns).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chest {
    pub pack: u32,
    pub group: u32,
    pub place: Place,
    pub reward: Reward,
    pub key: u32,
    pub shot: ChestShot,
}

/// The cameras a chest's open plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChestShot {
    /// The disc chest's own (its script group's cameras 0 and 1), moved with the chest: none when it has none.
    #[default]
    Own,
    /// None: the view stays with the hero.
    Off,
    /// The user's cameras (`camera` lines): the first at the open, the second (when given) before the end.
    Cameras(u32, Option<u32>),
}

/// A dig site (docs/EDITOR-ROADMAP.md part 48): it looks like dig site `group` (a script group of kind 6) of world `pack`
/// on the disc and is dug up as the game's are (SPEC-0051 section 10), once in the saved game. Undug, its marker shows
/// while its map is held; the hero standing in its sphere with the map held digs it up (placed and held, the site's
/// cameras, effects 4036 and 790, the camera shake, the site's clips, the hero's animation 186), and its `reward`
/// drops toward him, the coins 0.4 s apart; afterwards it shows the dug look. Its map is given by an event's `map ID`
/// action, or by picking up the added item `map` names (a Treasure Map, item 175, as the game's map pickups give
/// theirs); the map isn't used up. Its place is where the disc site's object 0 stands, at the height of the site's
/// locator (the ground the hero digs from; the object lies buried below it), turned so the hero digs facing along the
/// place's turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dig {
    pub pack: u32,
    pub group: u32,
    pub place: Place,
    pub reward: Reward,
    pub map: Option<u32>,
}

/// The game's Treasure Map item (SPEC-0021 Treasure maps): picked up, it gives a map, not an item.
pub const TREASURE_MAP: u32 = 175;

impl Dig {
    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = format!("{} {}{}", self.pack, self.group, reward_text(self.reward));
        if let Some(m) = self.map {
            let _ = write!(s, " map {m}");
        }
        s
    }
}

/// A reward as a chest's or a dig's line writes it after its look: ` item ID COUNT`, ` money N`, or nothing.
fn reward_text(r: Reward) -> String {
    match r {
        Reward::Nothing => String::new(),
        Reward::Item { id, count } => format!(" item {id} {count}"),
        Reward::Money(n) => format!(" money {n}"),
    }
}

/// A reward read after a dig's look: `item ID COUNT`, `money N`, or nothing.
fn read_reward(c: &mut Cursor) -> Result<Reward, String> {
    Ok(match c.peek_bare() {
        Some("item") => {
            c.at += 1;
            Reward::Item { id: c.number("the item")?, count: c.number("how many")? }
        }
        Some("money") => {
            c.at += 1;
            Reward::Money(c.number("the NeoPoints")?)
        }
        _ => Reward::Nothing,
    })
}

/// A dig's line after its id, its place included.
fn read_dig(c: &mut Cursor) -> Result<Dig, String> {
    let (pack, group) = (c.number("the dig site's world")?, c.number("the dig site's group (--level-catalog dig)")?);
    let reward = read_reward(c)?;
    let map = if c.peek_bare() == Some("map") {
        c.at += 1;
        Some(c.number("the added item that is its map")?)
    } else {
        None
    };
    let place = c.place()?;
    c.end()?;
    Ok(Dig { pack, group, place, reward, map })
}

/// A breakable: it looks like breakable `index` (an entry of the type-29 placed-object chunk's second list) of world
/// `pack` on the disc and breaks as the game's own breakables break (SPEC-0048 Break routes: the hero's swing, a
/// landing, a shot; its element gate, pieces, cue and blast), dropping its reward where it stood; with `once` it stays
/// broken in the saved game, otherwise it is whole again when the world is entered again. With `after`, it is a
/// later stage of a chain, as the game's switch groups chain their breakables (SPEC-0048 Switch groups): not drawn
/// and not hit until breakable `after` breaks, then shown at once and breakable 0.4 s later. One that another names
/// in its `after` takes a hit as the chain hook does: it breaks with no cue and no push. With `element` (part 47) its
/// element class is set: an element gate, broken only by an attack of that Mote's kind (SPEC-0048 Break routes,
/// step 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breakable {
    pub pack: u32,
    pub index: u32,
    pub place: Place,
    pub reward: Reward,
    pub once: bool,
    pub after: Option<u32>,
    /// Its element class (SPEC-0048 +0x5E): 0 any attack acts on it, 1 to 6 only one of that Mote kind (`ELEMENTS`);
    /// None keeps the disc breakable's own.
    pub element: Option<u8>,
}

/// The shapes a hill can have: a round hill, a hill with a flat top, a round dip, a pit with a flat bottom; and from
/// `ROCK_SHAPES` on, rock (this build's own): a cliff (a block of ground with sheer sides), a cave (a cliff with an
/// opening in its front that goes most of the way in), a tunnel (an opening that goes through) and steps (a flight
/// cut into the ground, rising along its depth).
pub const HILL_SHAPES: [&str; 8] = ["round", "flat", "dip", "pit", "cliff", "cave", "tunnel", "steps"];
pub const ROCK_SHAPES: u32 = 4;
/// How high a cave's or a tunnel's opening must be for the hero to walk in (his body is 3.5 high).
pub const ROCK_OPENING_LOW: f32 = 4.0;
/// How far a hill may rise or sink, and how wide it may be.
pub const HILL_HEIGHT: f32 = 200.0;
pub const HILL_WIDTH: (f32, f32) = (1.0, 1000.0);

/// A hill of the ground of a user's world (this build's own): over its footprint, `size[0]` by `size[2]` turned by its
/// yaw, the ground rises by its shape's height times `size[1]` (a dip or a pit sinks instead). Its place's height is
/// not used: hills stand on the floor, and add up where they meet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hill {
    pub place: Place,
    pub shape: u32,
}

impl Hill {
    /// How far it raises (or lowers) the ground at (x, z).
    pub fn lift(&self, x: f32, z: f32) -> f32 {
        if self.is_rock() {
            return 0.0;
        }
        let (yaw_s, yaw_c) = self.place.turn[0].to_radians().sin_cos();
        let (dx, dz) = (x - self.place.at[0], z - self.place.at[2]);
        // Along the place's x and z axes (yaw only).
        let (lx, lz) = (dx * yaw_c - dz * yaw_s, dx * yaw_s + dz * yaw_c);
        let (u, v) = (lx / (self.place.size[0] * 0.5).max(0.01), lz / (self.place.size[2] * 0.5).max(0.01));
        let r = u.hypot(v);
        if r >= 1.0 {
            return 0.0;
        }
        let round = |r: f32| 0.5 * (1.0 + (std::f32::consts::PI * r).cos());
        // A flat top over the inner half, then the round fall to the edge.
        let flat = |r: f32| if r <= 0.5 { 1.0 } else { round((r - 0.5) / 0.5) };
        let h = self.place.size[1];
        match self.shape {
            1 => h * flat(r),
            2 => -h * round(r),
            3 => -h * flat(r),
            _ => h * round(r),
        }
    }

    /// Whether it is rock (a cliff, a cave, a tunnel or steps) rather than a rise or a fall of the ground.
    pub fn is_rock(&self) -> bool {
        self.shape >= ROCK_SHAPES
    }

    /// A cave's or a tunnel's opening: its width, its height (the rock's height less the roof over it) and, for a
    /// cave, how thick the rock is behind its end (this build's own proportions).
    pub fn opening(&self) -> (f32, f32, f32) {
        let [w, h, d] = self.place.size.map(f32::abs);
        let width = (w * 0.4).max(3.0).min(w * 0.8);
        let roof = (h * 0.25).clamp(0.5, 3.0).min(h * 0.5);
        let back = if self.shape == ROCK_SHAPES + 1 { (d * 0.3).clamp(1.0, 6.0).min(d * 0.5) } else { 0.0 };
        (width, h - roof, back)
    }

    /// The square on the ground that holds its footprint: (lowest x, lowest z, highest x, highest z).
    pub fn bounds(&self) -> [f32; 4] {
        let (s, c) = self.place.turn[0].to_radians().sin_cos();
        let (a, b) = (self.place.size[0] * 0.5, self.place.size[2] * 0.5);
        let (ex, ez) = ((a * c).abs() + (b * s).abs(), (a * s).abs() + (b * c).abs());
        let [x, _, z] = self.place.at;
        [x - ex, z - ez, x + ex, z + ez]
    }
}

/// The ground's height at (x, z) of a user's world: the floor's 0 plus every hill's lift; and its normal, from the
/// heights a little to each side.
pub fn land_height(hills: &[Hill], x: f32, z: f32) -> f32 {
    hills.iter().map(|h| h.lift(x, z)).sum()
}

pub fn land_normal(hills: &[Hill], x: f32, z: f32) -> Vec3 {
    Land { hills, terrain: None }.normal(x, z)
}

/// Land is too steep to walk up where its normal's height is under this (about 35 degrees): past the ground the game
/// still lets the hero jump from (SPEC-0033 Behavior 50's walkable ground, normal y at least 0.82).
pub const LAND_STEEP: f32 = 0.82;

/// A user's world's land: the floor raised and lowered by its hills and its sculpted terrain (docs/EDITOR-ROADMAP.md
/// part 32), which add up where they meet.
#[derive(Clone, Copy, Debug, Default)]
pub struct Land<'a> {
    pub hills: &'a [Hill],
    pub terrain: Option<&'a Terrain>,
}

impl Land<'_> {
    /// The ground's height at (x, z).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        land_height(self.hills, x, z) + self.terrain.map_or(0.0, |t| t.height(x, z))
    }

    /// The ground's normal at (x, z), from the heights a little to each side.
    pub fn normal(&self, x: f32, z: f32) -> Vec3 {
        const E: f32 = 0.05;
        let gx = (self.height(x + E, z) - self.height(x - E, z)) / (2.0 * E);
        let gz = (self.height(x, z + E) - self.height(x, z - E)) / (2.0 * E);
        let l = (gx * gx + 1.0 + gz * gz).sqrt();
        [-gx / l, 1.0 / l, -gz / l]
    }

    /// Whether it is the flat floor all over (no hill that raises or lowers it, no terrain height).
    pub fn is_flat(&self) -> bool {
        self.hills.iter().all(Hill::is_rock) && self.terrain.is_none_or(Terrain::is_flat)
    }

    /// A step from `from` to `to` with its part up land too steep to walk taken away (`LAND_STEEP`), so the walker
    /// goes along the slope instead (this build's own: the game's own levels wall their steep ground). Only a step
    /// that would take the feet under the ground there is held. Returns whether it was.
    pub fn hold(&self, from: Vec3, to: &mut Vec3) -> bool {
        let n = self.normal(to[0], to[2]);
        if n[1] >= LAND_STEEP || to[1] > self.height(to[0], to[2]) + 0.1 {
            return false;
        }
        // Up the slope, along the ground.
        let (gx, gz) = (-n[0], -n[2]);
        let gl = gx.hypot(gz);
        let (mx, mz) = (to[0] - from[0], to[2] - from[2]);
        let up = (mx * gx + mz * gz) / gl.max(1e-6);
        if gl < 1e-6 || up <= 0.0 {
            return false;
        }
        to[0] = from[0] + mx - up * gx / gl;
        to[2] = from[2] + mz - up * gz / gl;
        true
    }
}

/// A patch of a world's ground painted in one of the floor's looks (`GROUNDS`; this build's own): an oval, or with
/// `square` a rectangle, `size[0]` by `size[2]` turned by its yaw, with a soft ragged edge, laid on the ground under it
/// from its place's height up to `size[1]` above it. With `texture` it is that texture of a disc world's ground
/// instead (part 40); one copy of its picture covers `repeat` units; `soft` (0 to 1) is the share of the way in from
/// its edge over which it fades in (0: cut along its ragged edge).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub place: Place,
    pub look: u32,
    pub square: bool,
    pub texture: Option<GroundTexture>,
    pub repeat: f32,
    pub soft: f32,
}

impl Paint {
    /// A paint of floor look `look` (its picture as the floor has it, a ragged edge).
    pub fn of_look(place: Place, look: u32) -> Paint {
        Paint { place, look, square: false, texture: None, repeat: crate::terrain::LOOK_REPEAT, soft: 0.0 }
    }

    /// Its look as the file writes it, and its square, repeat and softness: `sand square repeat 8 soft 0.5`.
    pub fn settings(&self) -> String {
        let mut s = ground_look_text(self.look, self.texture);
        if self.square {
            s.push_str(" square");
        }
        if self.repeat != crate::terrain::default_repeat(self.texture.is_some()) {
            let _ = write!(s, " repeat {}", self.repeat);
        }
        if self.soft > 0.0 {
            let _ = write!(s, " soft {}", self.soft);
        }
        s
    }
}

/// A look as the file writes it: a floor look's word (`GROUNDS`), or `texture PACK N` (part 40).
pub fn ground_look_text(look: u32, texture: Option<GroundTexture>) -> String {
    match texture {
        Some(t) => format!("texture {} {}", t.pack, t.group),
        None => GROUNDS.get(look as usize).copied().unwrap_or(GROUNDS[0]).to_string(),
    }
}

/// A look: a floor look's word or `texture PACK N`.
fn read_ground_look(c: &mut Cursor) -> Result<(u32, Option<GroundTexture>), String> {
    let w = c.bare("a ground's look")?;
    if w == "texture" {
        let pack: u32 = c.number("the disc world whose ground texture it is")?;
        let group: u32 = c.number("the texture's number (--level-catalog texture lists them)")?;
        return Ok((0, Some(GroundTexture { pack, group })));
    }
    let look = GROUNDS.iter().position(|g| *g == w).ok_or_else(|| format!("\"{w}\" isn't a ground's look ({}, or texture PACK N)", GROUNDS.join(", ")))?;
    Ok((look as u32, None))
}

/// `repeat S` (units one copy of a look's picture covers).
fn read_repeat(c: &mut Cursor) -> Result<f32, String> {
    let r = c.float("how many units one copy of its picture covers")?;
    let (lo, hi) = crate::terrain::REPEATS;
    if !(lo..=hi).contains(&r) {
        return Err(format!("a repeat is {lo} to {hi} units"));
    }
    Ok(r)
}

/// A paint's look and settings, as `Paint::settings` writes them (its place left out).
fn read_paint(c: &mut Cursor) -> Result<Paint, String> {
    let (look, texture) = read_ground_look(c)?;
    let mut p = Paint { place: Place::default(), look, square: false, texture, repeat: crate::terrain::default_repeat(texture.is_some()), soft: 0.0 };
    loop {
        match c.peek_bare() {
            Some("square") => {
                c.at += 1;
                p.square = true;
            }
            Some("repeat") => {
                c.at += 1;
                p.repeat = read_repeat(c)?;
            }
            Some("soft") => {
                c.at += 1;
                p.soft = c.float("how soft its edge is (0 to 1)")?;
                if !(0.0..=1.0).contains(&p.soft) {
                    return Err("a paint's soft edge is 0 (cut) to 1 (fading in all the way to its middle)".into());
                }
            }
            _ => break,
        }
    }
    Ok(p)
}

/// A terrain layer's line after its number: its look and repeat (`layer N LOOK [repeat S]`).
pub fn layer_text(l: &Layer) -> String {
    let mut s = ground_look_text(l.look, l.texture);
    if l.repeat != crate::terrain::default_repeat(l.texture.is_some()) {
        let _ = write!(s, " repeat {}", l.repeat);
    }
    s
}

impl Paint {
    /// How far out (x, z) is: 0 at the middle, 1 on the edge (more outside it), by the oval or the rectangle.
    pub fn reach(&self, x: f32, z: f32) -> f32 {
        let (s, c) = self.place.turn[0].to_radians().sin_cos();
        let (dx, dz) = (x - self.place.at[0], z - self.place.at[2]);
        let (lx, lz) = (dx * c - dz * s, dx * s + dz * c);
        let (u, v) = (lx / (self.place.size[0] * 0.5).abs().max(0.01), lz / (self.place.size[2] * 0.5).abs().max(0.01));
        if self.square { u.abs().max(v.abs()) } else { u.hypot(v) }
    }
}

/// Plants painted into a world (docs/EDITOR-ROADMAP.md part 36; the painting is this build's own, the plants are
/// SPEC-0060's): the plants of foliage key `key` (its family and models, Behavior 1), their models read from disc world
/// `world` (which must register them), at the spots the brush painted and, with `fill`, that many more spread over the
/// piece's area at least `apart` from each other. In play they are the game's own foliage: bushes are cut and drop,
/// reeds bend, key 4's trunks stop the hero. Each spot is in the piece's own frame (moving or turning the piece moves
/// them all) with its yaw from the piece's and its scale; in play it stands on the highest ground at or below 8 above
/// it.
#[derive(Clone, Debug, PartialEq)]
pub struct Plants {
    pub place: Place,
    pub world: u32,
    pub key: u32,
    /// The colour bytes each plant keeps (R, G, B, A, 128 = 1.0): only a far sprite (grass) shows them (SPEC-0060
    /// Plant colour in the draw).
    pub shade: [u8; 4],
    pub fill: u32,
    pub apart: f32,
    pub spots: Vec<Spot>,
}

/// One painted plant: its foot in the piece's frame, its yaw in degrees from the piece's, and its scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
}

/// The shade most of the disc's plants keep (SPEC-0060 Placement step 8: 64, 64, 64, 128).
pub const PLANT_SHADE: [u8; 4] = [64, 64, 64, 128];
/// The space a fill keeps between its plants unless told (`apart`).
pub const FILL_APART: f32 = 2.0;
/// The most plants a fill makes, and the most spots a piece keeps.
pub const FILL_MOST: u32 = 2000;
pub const SPOTS_MOST: usize = 5000;

/// The plant brush (part 36, as Unity's Paint Trees): how far it reaches from its middle, how many plants it leaves
/// on each 100 square units, how far apart they stay at least, and their scales' range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlantBrush {
    pub radius: f32,
    pub density: f32,
    pub apart: f32,
    pub scale: [f32; 2],
}

impl Plants {
    /// A piece of no plants yet of `key` from `world`, at `at` (the area a square 2 x `reach` across).
    pub fn new(world: u32, key: u32, at: [f32; 3], reach: f32) -> Plants {
        let place = Place { at, turn: [0.0; 3], size: [2.0 * reach.max(0.5), 3.0, 2.0 * reach.max(0.5)] };
        Plants { place, world, key, shade: PLANT_SHADE, fill: 0, apart: FILL_APART, spots: Vec::new() }
    }

    /// Every plant: its foot in the world (before the ground), its yaw (radians) and its scale; the painted spots,
    /// then the fill's (`id` seeds them, so they stay where they are).
    pub fn plants(&self, id: u32) -> Vec<([f32; 3], f32, f32)> {
        let yaw0 = self.place.turn[0];
        self.spots.iter().chain(self.fill_spots(id).iter()).map(|s| (self.place.point(s.at), (s.yaw + yaw0).to_radians(), s.scale)).collect()
    }

    /// The fill's plants in the piece's frame: up to `fill` spots over its area, each `apart` or more from the others
    /// (painted ones too), with a yaw and a scale from the key's range, all from a hash of `id` (no generator state).
    pub fn fill_spots(&self, id: u32) -> Vec<Spot> {
        let Some(kind) = crate::foliage::kind(self.key) else { return Vec::new() };
        let (hx, hz) = (self.place.size[0] * 0.5, self.place.size[2] * 0.5);
        let mut out: Vec<Spot> = Vec::new();
        let apart2 = self.apart * self.apart;
        let tries = self.fill.min(FILL_MOST) * 30;
        for k in 0..tries {
            if out.len() >= self.fill.min(FILL_MOST) as usize {
                break;
            }
            let r = |n: u32| hash01(id, k, n);
            let (x, z) = (hx * (2.0 * r(0) - 1.0), hz * (2.0 * r(1) - 1.0));
            if out.iter().chain(&self.spots).any(|s| (s.at[0] - x).powi(2) + (s.at[2] - z).powi(2) < apart2) {
                continue;
            }
            let scale = kind.s0 + (crate::foliage::scale_max(&kind) - kind.s0) * r(2);
            out.push(Spot { at: [x, 0.0, z], yaw: (360.0 * r(3) - 180.0).round(), scale: round2(scale) });
        }
        out
    }

    /// One dab of the brush with its middle at `centre` (on the ground): new spots in its circle until it holds its
    /// density's share (each `apart` or more from every plant), on the ground `ground` gives under each, with a yaw
    /// and a scale in the brush's range from `seed`. Returns how many it added.
    pub fn paint(&mut self, centre: [f32; 3], brush: &PlantBrush, seed: u32, ground: &dyn Fn(f32, f32) -> f32) -> usize {
        let r = brush.radius.max(0.25);
        let want = (brush.density.max(0.0) * std::f32::consts::PI * r * r / 100.0).round() as usize;
        let world: Vec<[f32; 3]> = self.spots.iter().map(|s| self.place.point(s.at)).collect();
        let near = |p: &[f32; 3], x: f32, z: f32, d: f32| (p[0] - x).powi(2) + (p[2] - z).powi(2) < d * d;
        let have = world.iter().filter(|p| near(p, centre[0], centre[2], r)).count();
        let mut added: Vec<[f32; 3]> = Vec::new();
        let mut k = 0;
        while have + added.len() < want && k < 40 * want.max(1) as u32 && self.spots.len() < SPOTS_MOST {
            let try_k = k;
            let h = |n: u32| hash01(seed, try_k, n);
            k += 1;
            let (a, d) = (std::f32::consts::TAU * h(0), r * h(1).sqrt());
            let (x, z) = (centre[0] + d * a.cos(), centre[2] + d * a.sin());
            if world.iter().chain(&added).any(|p| near(p, x, z, brush.apart)) {
                continue;
            }
            let at = [x, ground(x, z), z];
            let lo = brush.scale[0].min(brush.scale[1]);
            let scale = round2(lo + (brush.scale[0].max(brush.scale[1]) - lo) * h(2));
            let local = self.place.local(at);
            self.spots.push(Spot { at: local.map(round2), yaw: (360.0 * h(3) - 180.0).round(), scale: scale.max(0.05) });
            added.push(at);
        }
        if !added.is_empty() {
            self.fit();
        }
        added.len()
    }

    /// The painted spots within `radius` of (x, z) taken away. Returns how many.
    pub fn erase(&mut self, x: f32, z: f32, radius: f32) -> usize {
        let before = self.spots.len();
        let place = self.place;
        self.spots.retain(|s| {
            let p = place.point(s.at);
            (p[0] - x).powi(2) + (p[2] - z).powi(2) >= radius * radius
        });
        before - self.spots.len()
    }

    /// The area grown to hold every painted spot (with a fill the area is the fill's, and stays).
    pub fn fit(&mut self) {
        if self.fill > 0 {
            return;
        }
        let (mx, mz) = self.spots.iter().fold((0.0f32, 0.0f32), |(a, b), s| (a.max(s.at[0].abs()), b.max(s.at[2].abs())));
        self.place.size[0] = round2(self.place.size[0].max(2.0 * mx + 2.0));
        self.place.size[2] = round2(self.place.size[2].max(2.0 * mz + 2.0));
    }

    /// Its settings as the line writes them after the id (the Inspector's Settings line).
    pub fn settings(&self) -> String {
        let mut s = format!("world {} key {}", self.world, self.key);
        if self.shade != PLANT_SHADE {
            let _ = write!(s, " shade {} {} {} {}", self.shade[0], self.shade[1], self.shade[2], self.shade[3]);
        }
        if self.fill > 0 {
            let _ = write!(s, " fill {}", self.fill);
            if self.apart != FILL_APART {
                let _ = write!(s, " apart {}", self.apart);
            }
        }
        s
    }
}

/// A number kept to hundredths (the spots' positions and scales, so a level's file stays short).
fn round2(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

/// A number in [0, 1) from three words, the same each time (splitmix64 of them).
pub fn hash01(a: u32, b: u32, c: u32) -> f32 {
    let mut z = ((a as u64) << 40) ^ ((b as u64) << 8) ^ (c as u64) ^ 0x9E37_79B9_7F4A_7C15;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// A plants line's settings: `world PACK key KEY [shade R G B A] [fill N [apart D]]`.
fn read_plants(c: &mut Cursor) -> Result<Plants, String> {
    if c.bare("world")? != "world" {
        return Err("plants start with world PACK (the disc world whose plants they are)".into());
    }
    let world: u32 = c.number("the world")?;
    if c.bare("key")? != "key" {
        return Err("expected key KEY (the foliage key, --level-catalog foliage)".into());
    }
    let key: u32 = c.number("the key")?;
    if crate::foliage::kind(key).is_none() {
        return Err(format!("foliage key {key} builds no plants (--level-catalog foliage lists each world's)"));
    }
    let mut p = Plants::new(world, key, [0.0; 3], 1.0);
    loop {
        match c.peek_bare() {
            Some("shade") => {
                c.at += 1;
                let mut b = [0u8; 4];
                for v in &mut b {
                    *v = c.number("a shade byte (0 to 255)")?;
                }
                p.shade = b;
            }
            Some("fill") => {
                c.at += 1;
                p.fill = c.number("how many plants")?;
                if p.fill > FILL_MOST {
                    return Err(format!("a fill makes at most {FILL_MOST} plants"));
                }
            }
            Some("apart") => {
                c.at += 1;
                p.apart = c.float("how far apart")?;
                if p.apart < 0.0 {
                    return Err("apart can't be below 0".into());
                }
            }
            _ => break,
        }
    }
    Ok(p)
}

/// A sheet of water, `size[0]` by `size[2]` turned by its yaw, its surface at its place's height. Wading water is
/// drawn and walked through (the game's linked-overlay water: more than the game's 2.3 over the hero drowns him and his
/// partner, SPEC-0055 section 9); deep water is the game's deadly water (SPEC-0055 8A: ground of kind 2 with the
/// deep-water surface word 8: the hero falls in with the splash, and comes back at point `back` (0 the world's start)
/// with 5 HP less, or with no point the game is over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    pub place: Place,
    pub deep: bool,
    pub back: Option<u32>,
    /// The disc world whose water it looks like (its scrolling water surface: picture, tint and scroll), else this
    /// build's own see-through ripples.
    pub look: Option<u32>,
    /// Its picture flowing one way (docs/EDITOR-ROADMAP.md part 52), instead of the look's own drift.
    pub flow: Option<Flow>,
}

/// How a sheet of water's picture flows (docs/EDITOR-ROADMAP.md part 52): `speed` units a second along the sheet's
/// own forward (+z) turned `turn` degrees about its up (positive toward its +x). The game's level water moves only by
/// its material's UV scroll (SPEC-0046 Level water; SPEC-0003 UV mode 2: each pass adds frac(s x N) to the picture's
/// coordinates, N the 16-bit pass counter), so a flow is a scroll whose speed per pass is worked out here from the
/// units a second and how often the picture repeats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flow {
    pub speed: f32,
    pub turn: f32,
}

/// A flow's speeds, in units a second (the disc's water drifts 0.0075 to 1.2 pictures a second, SPEC-0046 Level water;
/// a picture is several units across).
pub const FLOW_SPEEDS: (f32, f32) = (0.0, 50.0);

impl Flow {
    /// The scroll per pass (60 passes a second, SPEC-0003 UV mode 2) of a picture repeating `per_unit` times a unit
    /// along the sheet's own x (U) and z (V): the picture moves with the water, so the coordinates under a still spot
    /// go back along the flow.
    pub fn scroll(&self, per_unit: f32) -> [f32; 2] {
        let (s, c) = self.turn.to_radians().sin_cos();
        let k = -self.speed * per_unit / 60.0;
        [s * k, c * k]
    }

    /// `S [D]` as a line writes it after `flow`.
    pub fn text(&self) -> String {
        if self.turn == 0.0 {
            format!("{}", self.speed)
        } else {
            format!("{} {}", self.speed, self.turn)
        }
    }
}

/// `flow S [D]` after its word.
fn read_flow(c: &mut Cursor) -> Result<Flow, String> {
    let speed = c.float("how fast it flows (units a second)")?;
    if !(FLOW_SPEEDS.0..=FLOW_SPEEDS.1).contains(&speed) {
        return Err(format!("water flows {} to {} units a second", FLOW_SPEEDS.0, FLOW_SPEEDS.1));
    }
    let mut turn = 0.0;
    if c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) {
        turn = c.float("the way it flows (degrees from the water's forward)")?;
        if !turn.is_finite() || turn.abs() > 360.0 {
            return Err("the way water flows is -360 to 360 degrees from its forward".into());
        }
    }
    Ok(Flow { speed, turn })
}

impl Water {
    /// Whether (x, z) is over it.
    pub fn covers(&self, x: f32, z: f32) -> bool {
        let (s, c) = self.place.turn[0].to_radians().sin_cos();
        let (dx, dz) = (x - self.place.at[0], z - self.place.at[2]);
        let (lx, lz) = (dx * c - dz * s, dx * s + dz * c);
        lx.abs() <= self.place.size[0] * 0.5 && lz.abs() <= self.place.size[2] * 0.5
    }
}

/// A camera: a view the events' shots show (`Action::Camera`, `Action::Glide`), at its place looking along its turned
/// +z (yaw about +Y, then a positive pitch looking down, then roll), `fov` degrees high (its vertical field of view).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub place: Place,
    pub fov: f32,
}

/// A new camera's field of view: about the game's normal view (focal length 512: 2 atan(240 / 512), SPEC-0027
/// Cutscene camera tracks), and the widths allowed.
pub const CAMERA_FOV: f32 = 50.0;
pub const CAMERA_FOVS: (f32, f32) = (10.0, 120.0);

impl Camera {
    /// The focal length the game's camera tracks carry for this view (SPEC-0027: vertical field of view
    /// 2 atan(240 / S) at 640 by 480).
    pub fn focal(&self) -> f32 {
        240.0 / (self.fov.clamp(CAMERA_FOVS.0, CAMERA_FOVS.1).to_radians() * 0.5).tan()
    }
}

/// A mode (part 87; this build's own, for minigames: the game's own minigames are fixed code and have none). While an
/// event's `mode ID on` has it on, it takes over the camera (`camera`: left out, the hero's own camera stays), what the
/// controls do (`controls`: left out, they do as ever) and, if asked, the hero (`hide`: not drawn; `hold`: held where
/// he stands). When it ends (`mode ID off`, the hero dying, or his leaving the world) everything is as it was: the
/// hero's own camera, which it kept from the stick meanwhile, his controls and his look. Only one mode is on at a
/// time. Its place is the fixed camera's (looking along its turned +z, a positive pitch looking down, as a `camera`
/// piece's); `above`, `side` and `follow` look at the hero from `distance` away (`camera_view`).
///
/// Part 88: `lives NAME` makes value NAME the hero's lives while it is on: a death (a hit, a hazard, deadly ground or
/// deep water; not a `kill`) with NAME above 0 takes one and spares him, his health and magic filled, put back where
/// he stood when the mode came on; `hit` (`lives_hit`) takes a life for each hit that hurts him, instead of health.
/// With NAME at 0 or below the game's own death goes on.
///
/// Part 91: `score NAME` makes value NAME its score, and each `prize LEAST PRIZE` a prize for a score of LEAST or
/// more. An event's `mode ID win` or `mode ID lose` ends it won or lost: the score's best is kept, the prizes the
/// score reaches are given (won or lost), and the end screen shows the score and the best and offers a retry, which
/// starts the mode over.
#[derive(Clone, Debug, PartialEq)]
pub struct Mode {
    pub place: Place,
    pub camera: Option<ModeCamera>,
    pub distance: f32,
    pub fov: f32,
    pub controls: Option<ModeControls>,
    pub hide: bool,
    pub hold: bool,
    pub lives: Option<String>,
    pub lives_hit: bool,
    pub score: Option<String>,
    pub prizes: Vec<(i32, Prize)>,
}

/// The most prizes a mode has (part 91).
pub const MODE_PRIZES_MOST: usize = 16;

/// Where a mode's camera stands (`MODE_CAMERAS`): at the mode's own place (`Fixed`); straight above the hero looking
/// down, the mode's turn up the screen (`Above`); level with the hero, looking at him the way the mode's turn faces
/// (`Side`, its pitch tilting it); or behind the hero the way he faces, the mode's pitch above him (`Follow`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeCamera {
    Fixed,
    Above,
    Side,
    Follow,
}

/// What the controls do while a mode is on (`MODE_CONTROLS`): the stick walks the hero and no button does the game's
/// own thing (`Move`); the stick turns him where he stands and only the attack attacks (`Aim`); nothing moves him
/// (`Still`). Every button still reaches the `button` triggers, a text box still takes its buttons, and Start and
/// Select (the item screen and the pause) still open their pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeControls {
    Move,
    Aim,
    Still,
}

/// The mode cameras' and controls' words.
pub const MODE_CAMERAS: [&str; 4] = ["fixed", "above", "side", "follow"];
pub const MODE_CONTROLS: [&str; 3] = ["move", "aim", "none"];
/// How far a mode's camera stands from the hero when its line gives no distance, and the distances allowed.
pub const MODE_DISTANCE: f32 = 15.0;
pub const MODE_DISTANCES: (f32, f32) = (1.0, 500.0);
/// Where on the hero a following mode camera looks: his middle, this far over his feet.
pub const MODE_LOOK_UP: f32 = 1.75;

impl ModeCamera {
    pub fn word(self) -> &'static str {
        MODE_CAMERAS[self as usize]
    }
    pub fn of(w: &str) -> Option<Self> {
        [ModeCamera::Fixed, ModeCamera::Above, ModeCamera::Side, ModeCamera::Follow].into_iter().find(|c| c.word() == w)
    }
}

impl ModeControls {
    pub fn word(self) -> &'static str {
        MODE_CONTROLS[self as usize]
    }
    pub fn of(w: &str) -> Option<Self> {
        [ModeControls::Move, ModeControls::Aim, ModeControls::Still].into_iter().find(|c| c.word() == w)
    }
}

/// A mode camera's view: its eye, its right, up and forward (unit length) and its focal length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModeView {
    pub eye: Vec3,
    pub axes: [Vec3; 3],
    pub focal: f32,
}

impl Mode {
    /// A mode with nothing taken over yet, at a place.
    pub fn new(place: Place) -> Self {
        Mode { place, camera: None, distance: MODE_DISTANCE, fov: CAMERA_FOV, controls: None, hide: false, hold: false, lives: None, lives_hit: false, score: None, prizes: Vec::new() }
    }

    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = String::new();
        if let Some(k) = self.camera {
            let _ = write!(s, " camera {}", k.word());
            if k != ModeCamera::Fixed && self.distance != MODE_DISTANCE {
                let _ = write!(s, " {}", self.distance);
            }
        }
        if self.fov != CAMERA_FOV {
            let _ = write!(s, " fov {}", self.fov);
        }
        if let Some(c) = self.controls {
            let _ = write!(s, " controls {}", c.word());
        }
        if self.hide {
            s.push_str(" hide");
        }
        if self.hold {
            s.push_str(" hold");
        }
        // Part 88: its lives.
        if let Some(n) = &self.lives {
            let _ = write!(s, " lives {n}{}", if self.lives_hit { " hit" } else { "" });
        }
        // Part 91: its score, and its prizes by the score.
        if let Some(n) = &self.score {
            let _ = write!(s, " score {n}");
        }
        for (least, p) in &self.prizes {
            let _ = write!(s, " prize {least}{}", prizes_text(std::slice::from_ref(p)).trim_start().trim_start_matches("reward"));
        }
        s.trim_start().to_string()
    }

    /// Part 91: the prizes a score wins: each one whose least score it reaches, in the line's order.
    pub fn prizes_for(&self, score: i32) -> Vec<Prize> {
        self.prizes.iter().filter(|(least, _)| score >= *least).map(|(_, p)| *p).collect()
    }

    /// Its camera's view with the hero's feet at `feet` and (for `follow`) the camera's way round, `yaw` degrees (as a
    /// place's turn: 0 looks along +z); None when it leaves the hero's own camera.
    pub fn camera_view(&self, feet: Vec3, yaw: f32) -> Option<ModeView> {
        let kind = self.camera?;
        let focal = Camera { place: self.place, fov: self.fov }.focal();
        let look = [feet[0], feet[1] + MODE_LOOK_UP, feet[2]];
        let turn = match kind {
            ModeCamera::Fixed => self.place.turn,
            ModeCamera::Above => [self.place.turn[0], 90.0, 0.0],
            ModeCamera::Side => [self.place.turn[0], self.place.turn[1].clamp(-89.0, 89.0), 0.0],
            ModeCamera::Follow => [yaw, self.place.turn[1].clamp(-89.0, 89.0), 0.0],
        };
        let axes = Place { turn, ..Place::default() }.axes();
        let eye = match kind {
            ModeCamera::Fixed => self.place.at,
            _ => sub(look, mul(axes[2], self.distance)),
        };
        Some(ModeView { eye, axes, focal })
    }
}

/// The way along the ground the stick's push up goes on the screen of a view whose up and forward are `up` and
/// `forward`, and the way its push left goes (as the follow camera's rows: the hero walks by them): the forward's
/// level part, or the up's for a view looking almost straight down.
pub fn screen_rows(up: Vec3, forward: Vec3) -> (Vec3, Vec3) {
    let flat = |v: Vec3| {
        let l = (v[0] * v[0] + v[2] * v[2]).sqrt();
        (l > 1e-4).then(|| [v[0] / l, 0.0, v[2] / l])
    };
    let f = if forward[1].abs() > 0.9 { flat(up).or_else(|| flat(forward)) } else { flat(forward).or_else(|| flat(up)) }.unwrap_or([0.0, 0.0, 1.0]);
    (f, [f[2], 0.0, -f[0]])
}

/// What a mode leaves of the hero's input (part 87): `Move` the stick, `Aim` the attack (the stick turns him, which
/// the caller does: `aim_way`), `Still` nothing; `hold` takes the stick and the jump too. The text box has had its
/// buttons by then.
pub fn mode_input(input: &crate::hero::HeroInput, controls: Option<ModeControls>, hold: bool) -> crate::hero::HeroInput {
    use crate::hero::HeroInput;
    let mut out = match controls {
        None => *input,
        Some(ModeControls::Move) => HeroInput { side: input.side, forward: input.forward, ..HeroInput::default() },
        Some(ModeControls::Aim) => HeroInput { attack: input.attack, attack_held: input.attack_held, circle_held: input.circle_held, r2_held: input.r2_held, ..HeroInput::default() },
        Some(ModeControls::Still) => HeroInput::default(),
    };
    if hold {
        (out.side, out.forward, out.jump, out.run) = (0.0, 0.0, false, false);
    }
    out
}

/// The way an `aim` mode turns the hero for the stick's push (`side`, `forward`) on a view whose ground rows are `rows`
/// (`screen_rows`); None for a push under a fifth of the way.
pub fn aim_way(side: f32, forward: f32, rows: (Vec3, Vec3)) -> Option<Vec3> {
    if side.hypot(forward) < 0.2 {
        return None;
    }
    let (f, l) = rows;
    let v = [f[0] * forward + l[0] * side, 0.0, f[2] * forward + l[2] * side];
    let n = v[0].hypot(v[2]);
    (n > 1e-4).then(|| [v[0] / n, 0.0, v[2] / n])
}

/// A `button` trigger's words after `button`: `BUTTON [hold SECONDS] [mode ID]` (part 87).
fn read_button(c: &mut Cursor) -> Result<Trigger, String> {
    let w = c.bare("a button (jump, attack, talk, items, guard, run, l2, r2, l3, r3, up, down, left or right)")?;
    let button = button_of(&w).ok_or_else(|| format!("\"{w}\" isn't a button (jump, attack, talk, items, guard, run, l2, r2, l3, r3, up, down, left or right)"))?;
    let (mut hold_ms, mut mode) = (None, None);
    loop {
        match c.peek_bare() {
            Some("hold") => {
                c.at += 1;
                let s = c.float("how many seconds it is held")?;
                if !(0.05..=BUTTON_HOLD_MOST).contains(&s) {
                    return Err(format!("a button's hold is 0.05 to {BUTTON_HOLD_MOST} seconds"));
                }
                hold_ms = Some((s * 1000.0).round() as u32);
            }
            Some("mode") => {
                c.at += 1;
                mode = Some(c.number("the mode's id")?);
            }
            _ => break,
        }
    }
    Ok(Trigger::Button { button, hold_ms, mode })
}

/// One side of a `touch` (part 90): `hero` or a piece's id.
fn read_toucher(c: &mut Cursor) -> Result<Toucher, String> {
    if c.peek_bare() == Some("hero") {
        c.at += 1;
        return Ok(Toucher::Hero);
    }
    Ok(Toucher::Piece(c.number("hero or a piece's id")?))
}

/// `touch A B [within R]`'s words after `touch` (part 90).
fn read_touch(c: &mut Cursor) -> Result<Trigger, String> {
    let (a, b) = (read_toucher(c)?, read_toucher(c)?);
    if a == Toucher::Hero && b == Toucher::Hero {
        return Err("a touch names a piece on one side at least: touch hero ID".into());
    }
    let within_cm = if c.peek_bare() == Some("within") {
        c.at += 1;
        let r = c.float("how far apart they may be")?;
        if !(0.0..=crate::touch::TOUCH_WITHIN_MOST).contains(&r) {
            return Err(format!("a touch's within is 0 to {}", crate::touch::TOUCH_WITHIN_MOST));
        }
        Some((r * 100.0).round() as u32)
    } else {
        None
    };
    Ok(Trigger::Touch { a, b, within_cm })
}

/// `hit PIECE [times N]`'s words after `hit` (part 90).
fn read_hit_piece(c: &mut Cursor) -> Result<Trigger, String> {
    let id = c.number("the piece's id")?;
    let times = if c.peek_bare() == Some("times") {
        c.at += 1;
        let n: u32 = c.number("how many hits")?;
        if !(1..=crate::touch::HIT_TIMES_MOST).contains(&n) {
            return Err(format!("a hit's times is 1 to {}", crate::touch::HIT_TIMES_MOST));
        }
        n
    } else {
        1
    };
    Ok(Trigger::HitPiece { id, times })
}

/// A `touch` trigger from its words after `touch` (part 90; the editor's typed target: `hero 30 within 1`).
pub fn touch_trigger(text: &str) -> Result<Trigger, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let t = read_touch(&mut c)?;
    c.end()?;
    Ok(t)
}

/// A `hit PIECE` trigger from its words after `hit` (part 90; the editor's typed target: `20 times 3`).
pub fn hit_piece_trigger(text: &str) -> Result<Trigger, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let t = read_hit_piece(&mut c)?;
    c.end()?;
    Ok(t)
}

/// A `button` trigger from its words after `button` (the editor's typed target: `jump hold 2 mode 5`).
pub fn button_trigger(text: &str) -> Result<Trigger, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let t = read_button(&mut c)?;
    c.end()?;
    Ok(t)
}

/// `[camera fixed|above|side|follow [DISTANCE]] [fov FOV] [controls move|aim|none] [hide] [hold]`, then the place.
/// A list's pieces (part 88): one id or more, up to `LIST_MOST`.
fn read_members(c: &mut Cursor) -> Result<Vec<u32>, String> {
    let mut members = Vec::new();
    while next_whole(c) {
        members.push(c.number("a piece's id")?);
    }
    if members.is_empty() {
        return Err("a list names one piece or more: list ID PIECE PIECE ...".into());
    }
    if members.len() > LIST_MOST {
        return Err(format!("a list holds at most {LIST_MOST} pieces"));
    }
    Ok(members)
}

fn read_mode(c: &mut Cursor) -> Result<Mode, String> {
    let mut m = Mode::new(Place::default());
    loop {
        match c.peek_bare() {
            Some("camera") => {
                c.at += 1;
                let w = c.bare("fixed, above, side or follow")?;
                m.camera = Some(ModeCamera::of(&w).ok_or_else(|| format!("a mode's camera is fixed, above, side or follow, not \"{w}\""))?);
                if next_number(c) {
                    m.distance = c.float("the camera's distance")?;
                    if !(MODE_DISTANCES.0..=MODE_DISTANCES.1).contains(&m.distance) {
                        return Err(format!("a mode camera's distance is {} to {}", MODE_DISTANCES.0, MODE_DISTANCES.1));
                    }
                }
            }
            Some("fov") => {
                c.at += 1;
                m.fov = c.float("the field of view")?;
                if !(CAMERA_FOVS.0..=CAMERA_FOVS.1).contains(&m.fov) {
                    return Err(format!("a mode camera's field of view is {} to {} degrees", CAMERA_FOVS.0, CAMERA_FOVS.1));
                }
            }
            Some("controls") => {
                c.at += 1;
                let w = c.bare("move, aim or none")?;
                m.controls = Some(ModeControls::of(&w).ok_or_else(|| format!("a mode's controls are move, aim or none, not \"{w}\""))?);
            }
            Some("hide") => {
                c.at += 1;
                m.hide = true;
            }
            Some("hold") => {
                c.at += 1;
                m.hold = true;
            }
            // Part 88: the value that is the hero's lives while it is on, and whether a hit takes one.
            Some("lives") => {
                c.at += 1;
                m.lives = Some(value_name(c)?);
                m.lives_hit = c.peek_bare() == Some("hit");
                if m.lives_hit {
                    c.at += 1;
                }
            }
            // Part 91: the value that is its score, and a prize for a score of at least LEAST.
            Some("score") => {
                c.at += 1;
                m.score = Some(value_name(c)?);
            }
            Some("prize") => {
                c.at += 1;
                let least: i32 = c.number("the least score for the prize")?;
                let p = read_prize(c)?;
                if m.prizes.len() >= MODE_PRIZES_MOST {
                    return Err(format!("a mode has at most {MODE_PRIZES_MOST} prizes"));
                }
                m.prizes.push((least, p));
            }
            _ => break,
        }
    }
    m.place = c.place()?;
    m.place.size = [1.0; 3];
    c.end()?;
    Ok(m)
}

/// A lamp (this build's own piece): a point light at its place, as the game's type-3 point lights are (SPEC-0046
/// Character lights; SPEC-0028 section 2): `colour` (0 to 255) times `strength`, at full strength up to half its
/// `radius` and fading to nothing at 0.9 of it. It lights the characters by the game's own light walk (its entry
/// offered before the world's own lights, so a near lamp takes one of the two point-light slots), and the ground and
/// the models by this build's own vertex shading (`lamp_light`; the game lights no world geometry). `off`: it starts
/// off; an event's `show` turns it on and `hide` off.
/// One of the disc's effects placed in the level (docs/EDITOR-ROADMAP.md part 38): effect `fx` of the game's effect
/// table (SPEC-0034 section 2.2; any of them, in any world: the table is the game's one resource 9), played as the
/// game plays its placed effects (SPEC-0034 section 6, SPEC-0028 section 9 type 39): its frame the piece's turn, its
/// near or far emitters by the camera's distance, culled as its definition says, `scale` its per-placement scale S
/// (the sprites' size and the particles' travel). Running, it starts again each time its emitters run out, as the
/// game's placed records do; `once` plays it through once each time it starts instead (an `effect ID start`, and the
/// world entered unless it is `off`). `off`: it starts off; an `effect ID start` action starts it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub place: Place,
    pub fx: i32,
    pub scale: f32,
    pub once: bool,
    pub off: bool,
}

/// An effect's scale S: the disc's records use 0.15 to 8.
pub const EFFECT_SCALES: (f32, f32) = (0.1, 10.0);

impl Effect {
    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = self.fx.to_string();
        if self.scale != 1.0 {
            let _ = write!(s, " scale {}", self.scale);
        }
        if self.once {
            s.push_str(" once");
        }
        if self.off {
            s.push_str(" off");
        }
        s
    }
}

fn read_effect(c: &mut Cursor) -> Result<Effect, String> {
    let fx: i32 = c.number("the effect (--level-catalog effect lists them)")?;
    let mut e = Effect { place: Place::default(), fx, scale: 1.0, once: false, off: false };
    loop {
        match c.peek_bare() {
            Some("scale") => {
                c.at += 1;
                e.scale = c.float("the scale")?;
                if !(EFFECT_SCALES.0..=EFFECT_SCALES.1).contains(&e.scale) {
                    return Err(format!("an effect's scale is {} to {}", EFFECT_SCALES.0, EFFECT_SCALES.1));
                }
            }
            Some("once") => {
                c.at += 1;
                e.once = true;
            }
            Some("off") => {
                c.at += 1;
                e.off = true;
            }
            _ => break,
        }
    }
    e.place = c.place()?;
    e.place.size = [1.0; 3];
    c.end()?;
    Ok(e)
}

/// A minigame (docs/EDITOR-ROADMAP.md part 39): one of the game's own (the prize wheel, SPEC-0059 section 2; the time
/// trial, its section 5) or this build's own (a find game after its section 6, targets, a delivery after its section
/// 7), set out by the level. Its area (a box, `at` its bottom's middle) is where it starts: the wheel's Square
/// prompt, the trial's start gate, the find and targets games' field; a delivery has none. `off`: it starts only by
/// a `game ID start` action. Each ends won or lost (the `won ID` and `lost ID` triggers), with a score (`score ID`).
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub place: Place,
    pub kind: GameKind,
    pub off: bool,
}

/// What a minigame is.
#[derive(Clone, Debug, PartialEq)]
pub enum GameKind {
    /// The prize wheel: copy `copy` (1023, 758 or 1358) of the game's three, its fee, lines (of the copy's world),
    /// pay-outs and sounds, played by the game's rules; `model` an added model it turns and lights (as the 1023 wheel
    /// object's cells, by its display mask). Its score is the wins of its last game.
    Wheel { copy: u32, model: Option<u32> },
    /// A time trial (SPEC-0059 section 5's clock): walking through its gate starts the HUD clock counting up from
    /// 0 to `limit` seconds (`down`: down from `limit` to 0), and walking through the gate of point `finish` (a box
    /// of the gate's size on the point, turned as the point; none: the start gate again, once he has left it) stops
    /// it and shows the time held. Its score is the whole seconds taken; it is lost when the clock reaches its end.
    Trial { limit: u32, down: bool, finish: Option<u32> },
    /// A find game (this build's own, after SPEC-0059 section 6): added items or characters `things` to find (an
    /// item picked up, a character talked to), put at random distinct `spots` (points) when it starts, if any; with a
    /// `limit` the clock counts down from it, blinking red under 10 seconds, and at 0 the game is lost and the ones
    /// not found go. Its score is how many were found.
    Find { things: Vec<u32>, spots: Vec<u32>, limit: Option<u32> },
    /// Targets (this build's own): added things `things` knocked down by `hits` of the hero's blows, shots or Mote
    /// powers each (a 2 by 3 by 2 box on each), hidden when down; `limit` as a find game's. Its score is how many are
    /// down.
    Targets { things: Vec<u32>, hits: u32, limit: Option<u32> },
    /// A delivery (this build's own, after SPEC-0059 section 7's tasks): talking to character `from` (or a `game ID
    /// start`) gives the hero `count` of item `item`; talking to character `to` while he carries them takes every one
    /// and the delivery is done, in the saved game. Its score is 0 before it starts, 1 under way and 2 done.
    Delivery { item: u32, count: u32, from: Option<u32>, to: u32 },
    /// The Petpet shrine's Mortog yard (part 54; module 1363's puzzle, SPEC-0041, with SPEC-0029 Behavior 3 and
    /// SPEC-0030 rows 83 to 85): the Mortogs of the world (added characters of behaviour class 39) hold in its zone,
    /// a disc on its place as wide as its area, for a time drawn from `hold` (seconds) as the hero chases them in;
    /// each odd-numbered rise of the count widens the range by 5 seconds, and when `need` hold at once it is won and
    /// they hold for good. The world has one zone, as the game's (the last shrine started takes it). Its score is
    /// how many hold now.
    Shrine { need: u32, hold: (f32, f32) },
}

/// The kinds of minigame by their line's word.
pub const GAME_WORDS: [&str; 6] = ["wheel", "trial", "find", "targets", "delivery", "shrine"];
/// A shrine's count and hold range when its line leaves them out: module 1363's (four Mortogs; InitMortogBehavior's
/// 25 and 30 seconds, SPEC-0041), and the most it may need.
pub const SHRINE_NEED: u32 = 4;
pub const SHRINE_HOLD: (f32, f32) = (25.0, 30.0);
pub const SHRINE_NEED_MOST: u32 = 20;
/// A shrine's area when its line gives no size: a zone as module 1363's, 5.2 across its middle (SPEC-0029 Behavior
/// 3, Use in play: radius 5.2036).
pub const SHRINE_SIZE: [f32; 3] = [10.4, 4.0, 10.4];
/// The Mortog's package (SPEC-0047 G1: kind 5 is the Mortog, and kind k's package is 534 + k, `petpet::package`):
/// `add ID character 539 0` places one.
pub const MORTOG_REGION: u32 = 534 + 5;
/// A trial's clock when its line gives no `limit`: 600 seconds (as the 758 keeper's clock, SPEC-0059 section 5).
pub const TRIAL_LIMIT: u32 = 600;
/// The most seconds a game's clock may run, and the most blows a target may take.
pub const GAME_LIMIT_MOST: u32 = 5999;
pub const TARGET_HITS_MOST: u32 = 99;
/// A game's area when its line gives no size: the wheel's prompt area, a trial's gate, a field.
pub const WHEEL_SIZE: [f32; 3] = [6.0, 4.0, 6.0];
pub const TRIAL_SIZE: [f32; 3] = [6.0, 4.0, 2.0];
pub const FIELD_SIZE: [f32; 3] = [10.0, 4.0, 10.0];
/// The box on a target its blows must meet (width, height, depth).
pub const TARGET_BOX: [f32; 3] = [2.0, 3.0, 2.0];

impl GameKind {
    pub fn word(&self) -> &'static str {
        match self {
            GameKind::Wheel { .. } => "wheel",
            GameKind::Trial { .. } => "trial",
            GameKind::Find { .. } => "find",
            GameKind::Targets { .. } => "targets",
            GameKind::Delivery { .. } => "delivery",
            GameKind::Shrine { .. } => "shrine",
        }
    }

    /// A shrine's zone: its middle and its squared radius, half the area's width (the game's L, SPEC-0030 row 84).
    pub fn shrine_zone(place: &Place) -> (Vec3, f32) {
        (place.at, (place.size[0] * 0.5).powi(2))
    }

    /// The pieces it names: (the id, what it must be, the word on its line).
    pub fn names(&self) -> Vec<(u32, &'static [&'static str], &'static str)> {
        const ADDED: &[&str] = &["model", "character", "item", "scenery"];
        match self {
            GameKind::Wheel { model, .. } => model.iter().map(|&m| (m, &["model"][..], "model")).collect(),
            GameKind::Trial { finish, .. } => finish.iter().map(|&p| (p, &["point"][..], "finish")).collect(),
            GameKind::Find { things, spots, .. } => things.iter().map(|&t| (t, &["item", "character"][..], "things")).chain(spots.iter().map(|&p| (p, &["point"][..], "spots"))).collect(),
            GameKind::Targets { things, .. } => things.iter().map(|&t| (t, ADDED, "things")).collect(),
            GameKind::Delivery { from, to, .. } => from.iter().map(|&c| (c, &["character"][..], "from")).chain([(*to, &["character"][..], "to")]).collect(),
            GameKind::Shrine { .. } => Vec::new(),
        }
    }
}

impl Game {
    /// Whether a world point is inside its area (a delivery has none).
    pub fn contains(&self, p: Vec3) -> bool {
        if matches!(self.kind, GameKind::Delivery { .. }) {
            return false;
        }
        let l = self.place.local(p);
        let [w, h, d] = self.place.size;
        l[0].abs() <= w * 0.5 && (-EVENT_FLOOR_SLACK..=h).contains(&l[1]) && l[2].abs() <= d * 0.5
    }

    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = String::new();
        let list = |s: &mut String, word: &str, ids: &[u32]| {
            if !ids.is_empty() {
                s.push_str(word);
                for i in ids {
                    let _ = write!(s, " {i}");
                }
            }
        };
        match &self.kind {
            GameKind::Wheel { copy, model } => {
                if *copy != 1023 {
                    let _ = write!(s, " copy {copy}");
                }
                if let Some(m) = model {
                    let _ = write!(s, " model {m}");
                }
            }
            GameKind::Trial { limit, down, finish } => {
                if *limit != TRIAL_LIMIT {
                    let _ = write!(s, " limit {limit}");
                }
                if *down {
                    s.push_str(" down");
                }
                if let Some(f) = finish {
                    let _ = write!(s, " finish {f}");
                }
            }
            GameKind::Find { things, spots, limit } => {
                list(&mut s, " things", things);
                list(&mut s, " spots", spots);
                if let Some(l) = limit {
                    let _ = write!(s, " limit {l}");
                }
            }
            GameKind::Targets { things, hits, limit } => {
                list(&mut s, " things", things);
                if *hits != 1 {
                    let _ = write!(s, " hits {hits}");
                }
                if let Some(l) = limit {
                    let _ = write!(s, " limit {l}");
                }
            }
            GameKind::Delivery { item, count, from, to } => {
                let _ = write!(s, " {item}");
                if *count != 1 {
                    let _ = write!(s, " count {count}");
                }
                if let Some(f) = from {
                    let _ = write!(s, " from {f}");
                }
                let _ = write!(s, " to {to}");
            }
            GameKind::Shrine { need, hold } => {
                if *need != SHRINE_NEED {
                    let _ = write!(s, " need {need}");
                }
                if *hold != SHRINE_HOLD {
                    let _ = write!(s, " hold {} {}", hold.0, hold.1);
                }
            }
        }
        if self.off {
            s.push_str(" off");
        }
        s.trim_start().to_string()
    }
}

/// The ids after a list's word (`things 4 5 6`): at least one.
fn read_ids(c: &mut Cursor, what: &str) -> Result<Vec<u32>, String> {
    let mut v = Vec::new();
    while let Some(Ok(n)) = c.peek_bare().map(str::parse::<u32>) {
        c.at += 1;
        if !v.contains(&n) {
            v.push(n);
        }
    }
    if v.is_empty() {
        return Err(format!("expected {what}"));
    }
    Ok(v)
}

/// A game's seconds: 1 to `GAME_LIMIT_MOST`.
fn read_limit(c: &mut Cursor) -> Result<u32, String> {
    let s: u32 = c.number("the seconds")?;
    if !(1..=GAME_LIMIT_MOST).contains(&s) {
        return Err(format!("a game's clock runs 1 to {GAME_LIMIT_MOST} seconds"));
    }
    Ok(s)
}

/// A game's line after its id (`word` its kind), its place included (its area: `WHEEL_SIZE`, `TRIAL_SIZE` or
/// `FIELD_SIZE` if no size is given; a delivery's is 1 by 1 by 1).
fn read_game(c: &mut Cursor, word: &str) -> Result<Game, String> {
    let mut kind = match word {
        "wheel" => GameKind::Wheel { copy: 1023, model: None },
        "trial" => GameKind::Trial { limit: TRIAL_LIMIT, down: false, finish: None },
        "find" => GameKind::Find { things: Vec::new(), spots: Vec::new(), limit: None },
        "targets" => GameKind::Targets { things: Vec::new(), hits: 1, limit: None },
        "shrine" => GameKind::Shrine { need: SHRINE_NEED, hold: SHRINE_HOLD },
        _ => {
            let item: u32 = c.number("the item to carry")?;
            if item == 0 {
                return Err("a delivery carries an item above 0".into());
            }
            GameKind::Delivery { item, count: 1, from: None, to: 0 }
        }
    };
    let mut off = false;
    let mut to = false;
    loop {
        let w = c.peek_bare().unwrap_or("").to_string();
        match (&mut kind, w.as_str()) {
            (_, "off") => {
                c.at += 1;
                off = true;
            }
            (GameKind::Wheel { copy, .. }, "copy") => {
                c.at += 1;
                *copy = c.number("the copy (1023, 758 or 1358)")?;
                if !matches!(*copy, 1023 | 758 | 1358) {
                    return Err("a wheel is a copy of the game's 1023, 758 or 1358 wheel".into());
                }
            }
            (GameKind::Wheel { model, .. }, "model") => {
                c.at += 1;
                *model = Some(c.number("the added model's id")?);
            }
            (GameKind::Trial { limit, .. }, "limit") => {
                c.at += 1;
                *limit = read_limit(c)?;
            }
            (GameKind::Find { limit, .. } | GameKind::Targets { limit, .. }, "limit") => {
                c.at += 1;
                *limit = Some(read_limit(c)?);
            }
            (GameKind::Trial { down, .. }, "down") => {
                c.at += 1;
                *down = true;
            }
            (GameKind::Trial { finish, .. }, "finish") => {
                c.at += 1;
                *finish = Some(c.number("the finish point's id")?);
            }
            (GameKind::Find { things, .. } | GameKind::Targets { things, .. }, "things") => {
                c.at += 1;
                *things = read_ids(c, "the things' ids")?;
            }
            (GameKind::Find { spots, .. }, "spots") => {
                c.at += 1;
                *spots = read_ids(c, "the points' ids")?;
            }
            (GameKind::Targets { hits, .. }, "hits") => {
                c.at += 1;
                *hits = c.number("the blows a target takes")?;
                if !(1..=TARGET_HITS_MOST).contains(hits) {
                    return Err(format!("a target takes 1 to {TARGET_HITS_MOST} blows"));
                }
            }
            (GameKind::Delivery { count, .. }, "count") => {
                c.at += 1;
                *count = c.number("how many to carry")?;
                if !(1..=99).contains(count) {
                    return Err("a delivery carries 1 to 99".into());
                }
            }
            (GameKind::Delivery { from, .. }, "from") => {
                c.at += 1;
                *from = Some(c.number("the character's id")?);
            }
            (GameKind::Delivery { to: t, .. }, "to") => {
                c.at += 1;
                *t = c.number("the character's id")?;
                to = true;
            }
            (GameKind::Shrine { need, .. }, "need") => {
                c.at += 1;
                *need = c.number("how many Mortogs must hold")?;
                if !(1..=SHRINE_NEED_MOST).contains(need) {
                    return Err(format!("a shrine needs 1 to {SHRINE_NEED_MOST} Mortogs"));
                }
            }
            (GameKind::Shrine { hold, .. }, "hold") => {
                c.at += 1;
                let a: f32 = c.number("the shortest hold in seconds")?;
                let b: f32 = c.number("the longest hold in seconds")?;
                if !(a.is_finite() && b.is_finite() && 0.0 < a && a <= b && b <= 600.0) {
                    return Err("a shrine's hold is two seconds, the first above 0 and not above the second, at most 600".into());
                }
                *hold = (a, b);
            }
            _ => break,
        }
    }
    match &kind {
        GameKind::Find { things, .. } | GameKind::Targets { things, .. } if things.is_empty() => return Err(format!("a {word} game needs its things (things ID ID ...)")),
        GameKind::Delivery { .. } if !to => return Err("a delivery needs who it goes to (to ID)".into()),
        _ => {}
    }
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    let mut place = c.place()?;
    match &kind {
        GameKind::Delivery { .. } => place.size = [1.0; 3],
        _ if sized => {}
        GameKind::Wheel { .. } => place.size = WHEEL_SIZE,
        GameKind::Trial { .. } => place.size = TRIAL_SIZE,
        GameKind::Shrine { .. } => place.size = SHRINE_SIZE,
        _ => place.size = FIELD_SIZE,
    }
    c.end()?;
    Ok(Game { place, kind, off })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub place: Place,
    pub colour: [u8; 3],
    pub strength: f32,
    pub radius: f32,
    pub off: bool,
}

/// A lamp's colour, strength and radius when its line leaves them out, and the strengths and radii allowed (about the
/// disc's point lights': strengths 0.2 to 12.2, radii 0.6 to 118).
pub const LAMP_COLOUR: [u8; 3] = [255, 255, 255];
pub const LAMP_STRENGTH: f32 = 1.0;
pub const LAMP_RADIUS: f32 = 20.0;
pub const LAMP_STRENGTHS: (f32, f32) = (0.0, 12.0);
pub const LAMP_RADII: (f32, f32) = (1.0, 120.0);

/// The zone key a lamp's light entry carries: none of the game's (0 to 44), so the light walk's zone gate lets it
/// pass wherever the hero is.
pub const LAMP_ZONE: u8 = 255;

impl Lamp {
    /// Its light as the game's light entry: type 3 (a point light), flag 0, the colour's alpha 0.
    pub fn entry(&self) -> crate::charlight::Entry {
        let [r, g, b] = self.colour.map(f32::from);
        crate::charlight::Entry {
            position: self.place.at,
            direction: [0.0; 3],
            colour: [r, g, b, 0.0],
            kind: 3,
            strength: self.strength,
            flag: 0,
            radius: self.radius,
            radius_sq: self.radius * self.radius,
            zone: LAMP_ZONE,
        }
    }
}

/// The light the lamps that are on add at a point of the ground or a model whose surface has the unit normal `n`
/// (this build's own, after the game's lit vertex arithmetic, SPEC-0046 Light slots and the lit draw): for each lamp,
/// its colour times its weight (the type-3 falloff, `charlight::falloff`; nothing from 0.9 of its radius out) times
/// |n . l|, l the way to the lamp (either side: the world's surfaces are drawn from both), in the 0 to 255 units in
/// which 128 more doubles a colour. A zero normal takes the light whole.
pub fn lamp_light(lamps: &[Lamp], p: Vec3, n: Vec3) -> [f32; 3] {
    let mut out = [0.0; 3];
    for l in lamps.iter().filter(|l| !l.off) {
        let v = sub(l.place.at, p);
        let d = length(v);
        let w = crate::charlight::falloff(l.strength, l.radius, d);
        if w <= 0.0 {
            continue;
        }
        let facing = if d > 1e-4 && length(n) > 0.5 { (dot(n, v) / d).abs().min(1.0) } else { 1.0 };
        for (o, c) in out.iter_mut().zip(l.colour) {
            *o += f32::from(c) * w * facing;
        }
    }
    out
}

/// A haze zone (this build's own piece): while the camera's eye (with `hero`, the hero) is inside its box the haze is
/// `haze`, and within `fade` of the box it comes in by the game's rule for its atmosphere zones (SPEC-0028 section 11,
/// step 3: nearer than 1 it is whole, then t = 1 - (g - 1) / (fade - 1); the game's range is 50, the default), over
/// whatever haze the world has there. `at` is the middle of its bottom face. The game's zones are outlines on the
/// ground with no height, chosen from the eye only: the box and `hero` are this build's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazeZone {
    pub place: Place,
    pub haze: Haze,
    pub fade: f32,
    pub hero: bool,
}

/// A haze zone's fade when its line leaves it out (the game's zone range), and the fades allowed.
pub const HAZE_FADE: f32 = 50.0;
pub const HAZE_FADES: (f32, f32) = (0.0, 500.0);

impl HazeZone {
    /// The distance from a world point to its box (0 inside).
    pub fn distance(&self, p: Vec3) -> f32 {
        let l = self.place.local(p);
        let [w, h, d] = self.place.size;
        let out = |v: f32, lo: f32, hi: f32| (lo - v).max(v - hi).max(0.0);
        let (x, y, z) = (out(l[0], -w * 0.5, w * 0.5), out(l[1], 0.0, h), out(l[2], -d * 0.5, d * 0.5));
        (x * x + y * y + z * z).sqrt()
    }

    /// How much of its haze a point takes, 0 to 1 (the t of SPEC-0028 section 11 step 3, 1 inside or nearer than 1).
    pub fn weight(&self, p: Vec3) -> f32 {
        let g = self.distance(p);
        if g < 1.0 {
            1.0
        } else if self.fade > 1.0 && g <= self.fade {
            1.0 - (g - 1.0) / (self.fade - 1.0)
        } else {
            0.0
        }
    }
}

/// The sun of a user's world or of a light zone (docs/EDITOR-ROADMAP.md part 52): a directional light shining along its
/// turned +z (yaw about +Y, then a positive pitch down, as a camera looks), of colour `colour` (0 to 255) and strength
/// `strength`. Characters take it as the game's type-2 light with flag 1 (SPEC-0046 Character lights: slot 1, its
/// colour times its strength); the ground and the models take it at their corners by the game's lit-vertex arithmetic
/// (`Lighting`; this build's own, the game's world geometry being unlit, SPEC-0046 Light slots and the lit draw).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub yaw: f32,
    pub pitch: f32,
    pub colour: [u8; 3],
    pub strength: f32,
}

/// A sun's colour and strength when its line leaves them out (the strength is the game's default sun's, SPEC-0046
/// Scene default lights), and the strengths allowed.
pub const SUN_COLOUR: [u8; 3] = [255, 255, 255];
pub const SUN_STRENGTH: f32 = 0.25;
pub const SUN_STRENGTHS: (f32, f32) = (0.0, 2.0);
/// The ambient of a world or zone that names a sun and no ambient: half of the 128 that leaves a colour as it was
/// made, so under the default sun the side facing it keeps its colours and the side away from it is half as bright.
pub const SUN_AMBIENT: [u8; 3] = [64, 64, 64];

impl Sun {
    /// The way its light goes (a unit vector, down for a positive pitch).
    pub fn travel(&self) -> Vec3 {
        Place { at: [0.0; 3], turn: [self.yaw, self.pitch, 0.0], size: [1.0; 3] }.axes()[2]
    }

    /// Its light as the game's light entry: type 2 with flag 1 (slot 1), no radius, the colour's alpha 0, and the
    /// lamps' zone key (it passes the zone gate everywhere).
    pub fn entry(&self) -> crate::charlight::Entry {
        let [r, g, b] = self.colour.map(f32::from);
        crate::charlight::Entry { position: [0.0; 3], direction: self.travel(), colour: [r, g, b, 0.0], kind: 2, strength: self.strength, flag: 1, radius: -1.0, radius_sq: -1.0, zone: LAMP_ZONE }
    }

    /// `YAW PITCH [colour R G B] [strength S]` as a line writes it after `sun`.
    pub fn text(&self) -> String {
        let mut s = format!("{} {}", self.yaw, self.pitch);
        if self.colour != SUN_COLOUR {
            let _ = write!(s, " colour {} {} {}", self.colour[0], self.colour[1], self.colour[2]);
        }
        if self.strength != SUN_STRENGTH {
            let _ = write!(s, " strength {}", self.strength);
        }
        s
    }
}

/// `YAW PITCH [colour R G B] [strength S]` after `sun`.
fn read_sun(c: &mut Cursor) -> Result<Sun, String> {
    let yaw = c.float("the sun's yaw (the way it shines, in degrees about the up axis)")?;
    let pitch = c.float("the sun's pitch (degrees down from level: 90 straight down)")?;
    if !yaw.is_finite() || !(-90.0..=90.0).contains(&pitch) {
        return Err("a sun's pitch is -90 to 90 degrees (90: shining straight down)".into());
    }
    let mut sun = Sun { yaw, pitch, colour: SUN_COLOUR, strength: SUN_STRENGTH };
    loop {
        match c.peek_bare() {
            Some("colour" | "color") => {
                c.at += 1;
                sun.colour = read_rgb(c, "the sun's colour")?;
            }
            Some("strength") => {
                c.at += 1;
                sun.strength = c.float("the sun's strength")?;
                if !(SUN_STRENGTHS.0..=SUN_STRENGTHS.1).contains(&sun.strength) {
                    return Err(format!("a sun's strength is {} to {}", SUN_STRENGTHS.0, SUN_STRENGTHS.1));
                }
            }
            _ => break,
        }
    }
    Ok(sun)
}

/// Three numbers 0 to 255.
fn read_rgb(c: &mut Cursor, what: &str) -> Result<[u8; 3], String> {
    let mut out = [0u8; 3];
    for v in out.iter_mut() {
        *v = u8::try_from(c.number::<u32>(what)?).map_err(|_| "a colour is three numbers 0 to 255".to_string())?;
    }
    Ok(out)
}

/// An ambient light as the game's light entry: type 1 (slot 0), strength 1, no radius, the lamps' zone key.
pub fn ambient_entry(colour: [u8; 3]) -> crate::charlight::Entry {
    let [r, g, b] = colour.map(f32::from);
    crate::charlight::Entry { position: [0.0; 3], direction: [0.0; 3], colour: [r, g, b, 0.0], kind: 1, strength: 1.0, flag: 0, radius: -1.0, radius_sq: -1.0, zone: LAMP_ZONE }
}

/// The light-set record the characters take for a world's or a zone's sun and ambient: no gate, its sun in array A and
/// its ambient (or `SUN_AMBIENT` with a sun alone) in array C. Walked after the world's own records, its entries take
/// slots 0 and 1 from them (SPEC-0046 Character light slots: a type-1 entry takes slot 0, a flagged type-2 entry slot
/// 1, each replacing what was there). None when it names neither.
pub fn light_record(sun: Option<Sun>, ambient: Option<[u8; 3]>) -> Option<crate::charlight::Record> {
    let ambient = ambient.or(sun.map(|_| SUN_AMBIENT));
    (sun.is_some() || ambient.is_some()).then(|| crate::charlight::Record { gate: false, a: sun.iter().map(Sun::entry).collect(), b: Vec::new(), c: ambient.iter().map(|&a| ambient_entry(a)).collect() })
}

/// A light zone (docs/EDITOR-ROADMAP.md part 52; this build's own piece): inside its box the light is its own. The
/// ground and the models there are lit by its sun and ambient (`light_at`), coming in over `fade` units round the box
/// by the haze zones' rule; a character whose middle is inside it (or within half the fade) takes its sun and ambient
/// in slots 0 and 1, and its disc world's light sets (`sets`, as `light PACK`) instead of the world's, the game's 5
/// percent ease of each slot (SPEC-0046 Light slots and the lit draw, step 1) bringing the change in. A zone names what
/// it changes: one with an ambient only keeps the sun of what lies under it. `at` is the middle of its bottom face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightZone {
    pub place: Place,
    pub sun: Option<Sun>,
    pub ambient: Option<[u8; 3]>,
    pub sets: Option<u32>,
    pub fade: f32,
}

/// A light zone's fade when its line leaves it out, and the fades allowed.
pub const LIGHT_FADE: f32 = 5.0;
pub const LIGHT_FADES: (f32, f32) = (0.0, 100.0);

impl LightZone {
    /// How much of its light a point takes, 0 to 1: 1 inside its box (or nearer than 1), fading to 0 at `fade` from it
    /// (the haze zones' rule, `HazeZone::weight`).
    pub fn weight(&self, p: Vec3) -> f32 {
        self.as_haze_zone().weight(p)
    }

    /// The distance from a world point to its box (0 inside).
    pub fn distance(&self, p: Vec3) -> f32 {
        self.as_haze_zone().distance(p)
    }

    fn as_haze_zone(&self) -> HazeZone {
        HazeZone { place: self.place, haze: Haze::Off, fade: self.fade, hero: false }
    }

    /// Whether it changes the light of the ground and the models (a sun or an ambient; light sets light only the
    /// characters).
    pub fn lights_ground(&self) -> bool {
        self.sun.is_some() || self.ambient.is_some()
    }

    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = String::new();
        if let Some(sun) = &self.sun {
            let _ = write!(s, " sun {}", sun.text());
        }
        if let Some([r, g, b]) = self.ambient {
            let _ = write!(s, " ambient {r} {g} {b}");
        }
        if let Some(p) = self.sets {
            let _ = write!(s, " light {p}");
        }
        if self.fade != LIGHT_FADE {
            let _ = write!(s, " fade {}", self.fade);
        }
        s.trim_start().to_string()
    }
}

/// `[sun YAW PITCH [colour R G B] [strength S]] [ambient R G B] [light PACK] [fade F]` (in any order, at least one of
/// the first three), then the place.
fn read_light_zone(c: &mut Cursor) -> Result<LightZone, String> {
    let mut z = LightZone { place: Place::default(), sun: None, ambient: None, sets: None, fade: LIGHT_FADE };
    loop {
        match c.peek_bare() {
            Some("sun") => {
                c.at += 1;
                z.sun = Some(read_sun(c)?);
            }
            Some("ambient") => {
                c.at += 1;
                z.ambient = Some(read_rgb(c, "the ambient light's colour")?);
            }
            Some("light") => {
                c.at += 1;
                z.sets = Some(c.number("the disc world whose light sets it takes")?);
            }
            Some("fade") => {
                c.at += 1;
                z.fade = c.float("the fade")?;
                if !(LIGHT_FADES.0..=LIGHT_FADES.1).contains(&z.fade) {
                    return Err(format!("a light zone's fade is {} to {}", LIGHT_FADES.0, LIGHT_FADES.1));
                }
            }
            _ => break,
        }
    }
    if z.sun.is_none() && z.ambient.is_none() && z.sets.is_none() {
        return Err("a light zone needs its light: sun YAW PITCH [colour R G B] [strength S], ambient R G B, or light PACK".into());
    }
    z.place = c.place()?;
    c.end()?;
    Ok(z)
}

/// The light on the ground and the models (docs/EDITOR-ROADMAP.md part 52; this build's own, after the game's lit
/// vertex, SPEC-0046 Light slots and the lit draw, with one directional light): the ambient A and the sun's travel
/// direction and colour times strength C, in the 0 to 255 units in which 128 leaves a colour as it was made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lighting {
    pub ambient: [f32; 3],
    pub sun: Option<(Vec3, [f32; 3])>,
}

impl Lighting {
    /// Nothing set: every colour as it was made.
    pub const MADE: Lighting = Lighting { ambient: [128.0; 3], sun: None };

    /// A world's or a zone's light from its sun and ambient (an ambient of `SUN_AMBIENT` with a sun alone); None when it
    /// names neither.
    pub fn of(sun: Option<Sun>, ambient: Option<[u8; 3]>) -> Option<Lighting> {
        if sun.is_none() && ambient.is_none() {
            return None;
        }
        let ambient = ambient.unwrap_or(SUN_AMBIENT).map(f32::from);
        Some(Lighting { ambient, sun: sun.map(|s| (s.travel(), s.colour.map(|c| f32::from(c) * s.strength))) })
    }

    /// This light with a zone laid over it by its weight `t`: what the zone names (its ambient; its sun, with its own
    /// ambient or `SUN_AMBIENT`) moves `t` of the way to the zone's. A sun meeting none fades in from no colour along
    /// its own way, and the ways of two suns are blended.
    pub fn under(self, zone: &LightZone, t: f32) -> Lighting {
        let Some(z) = Lighting::of(zone.sun, zone.ambient) else { return self };
        let t = t.clamp(0.0, 1.0);
        let mix3 = |a: [f32; 3], b: [f32; 3]| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
        let mut out = self;
        out.ambient = mix3(self.ambient, z.ambient);
        if zone.sun.is_some() {
            out.sun = match (self.sun, z.sun) {
                (Some((d0, c0)), Some((d1, c1))) => {
                    let d = mix3(d0, d1);
                    let l = length(d);
                    Some((if l > 1e-4 { mul(d, 1.0 / l) } else { d1 }, mix3(c0, c1)))
                }
                (None, Some((d1, c1))) => Some((d1, mix3([0.0; 3], c1))),
                (s, None) => s,
            };
        }
        out
    }

    /// The light L at a surface of unit normal `n`: A + max(0, n . T) C, T the way toward the sun.
    pub fn at(&self, n: Vec3) -> [f32; 3] {
        self.lit(n, false)
    }

    /// The same for a surface lit on both sides, as the lamps light the disc's world parts (they carry no normals of
    /// their own, so a face's way out is unknown): A + |n . T| C.
    pub fn at_either(&self, n: Vec3) -> [f32; 3] {
        self.lit(n, true)
    }

    fn lit(&self, n: Vec3, both: bool) -> [f32; 3] {
        let mut out = self.ambient;
        if let Some((travel, c)) = self.sun {
            let d = -dot(n, travel);
            let d = if both { d.abs() } else { d }.clamp(0.0, 1.0);
            for k in 0..3 {
                out[k] += d * c[k];
            }
        }
        out
    }
}

/// The light at world point `p` of the ground or a model: the world's (`Lighting::MADE` when it names none) with each
/// light zone, in id order, laid over by its weight there; None where neither the world nor any zone gives a light.
pub fn light_at(world: Option<Lighting>, zones: &[LightZone], p: Vec3) -> Option<Lighting> {
    let mut out = world;
    for z in zones {
        let t = z.weight(p);
        if t > 0.0 && z.lights_ground() {
            out = Some(out.unwrap_or(Lighting::MADE).under(z, t));
        }
    }
    out
}

/// The light zone a character standing with its middle at `p` takes its lights from: the last in id order whose weight
/// there is at least a half.
pub fn character_zone(zones: &[LightZone], p: Vec3) -> Option<&LightZone> {
    zones.iter().rev().find(|z| z.weight(p) >= 0.5)
}

/// A music zone (docs/EDITOR-ROADMAP.md part 41; this build's own piece): while the hero is inside its box (the
/// smallest holding him, where zones overlap) the music is `tune`, changed as the game changes it between areas
/// (SPEC-0009 Transitions: the old bank fades, the new one starts from its first child and rises; the same bank goes
/// on). `at` is the middle of its bottom face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MusicZone {
    pub place: Place,
    pub tune: Tune,
}

impl MusicZone {
    /// Whether a world point is inside its box (feet a little under its bottom count).
    pub fn contains(&self, p: Vec3) -> bool {
        in_area(false, &self.place, p)
    }
}

/// `KEY|off`, then the place.
fn read_music_zone(c: &mut Cursor) -> Result<MusicZone, String> {
    let tune = read_tune(c)?;
    let place = c.place()?;
    c.end()?;
    Ok(MusicZone { place, tune })
}

/// A climbing piece (docs/EDITOR-ROADMAP.md part 46): one of the game's climbables, given to the game's own climbing code
/// as the records a disc world gives it (SPEC-0033 Behaviors 9, 13, 22A, 37, 49 and 51; `climb_records`). Its place is
/// a box as a solid box's (`at` the middle of its bottom, `size` its width, height and depth, its front its own +z),
/// except a grab line's (`at` its start; it runs along its own z for the size's depth, as thick as its width) and an
/// anchor's (`at` the point). `solid`: its box is also met and stood on as a solid box is (not drawn as one). `model`: an
/// added model (or scenery) is its look; without one it is drawn plain. Both looks are this build's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    pub place: Place,
    pub kind: ClimbKind,
    pub solid: bool,
    pub model: Option<u32>,
}

/// What a climbing piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClimbKind {
    /// A ladder (SPEC-0033 Behaviors 13 and 22, state 41): its front face a type-10 record of type -3, climbed rung by
    /// rung (rungs 0.45 + 1.25 k up it) and off its top, with the box's top as the face's top record.
    Ladder,
    /// A climb wall (SPEC-0033 Behaviors 22A and 51, state 21): its front face a type-10 record of type -2, and its top
    /// face another above it (left out where another climb wall stands on it in the same plane).
    Wall,
    /// A climb ceiling (`climbwall ID ceiling`): the box's bottom face a type-10 record of type -2 facing down, hung from
    /// in a jump and crossed hand over hand (the ceiling grab of Behavior 22A; state 21's sub-modes 18 and 4).
    Ceiling,
    /// A ledge (SPEC-0033 Behaviors 37, 49 and 51; states 30, 35, 37 and 47): the top edge of the box's front face a
    /// frame record of type 0 (SPEC-0018 Climb and hang data), hung from, shimmied along and climbed onto; ledges whose
    /// ends meet are joined (links 1 and 3).
    Ledge,
    /// A grab line (SPEC-0033 Behavior 9, state 28): a line cylinder taken hold of in a jump and slid along to its end.
    Line,
    /// A Rope Gun anchor (SPEC-0033 State 27; SPEC-0030 row 126): an aim target the Rope Gun (item 36) fires at.
    Anchor,
}

/// The words that start a climbing piece's line.
pub const CLIMB_WORDS: [&str; 5] = ["ladder", "climbwall", "ledge", "grabline", "anchor"];
/// A climbing piece's size when its line gives none: a ladder twice the climb's 0.8 along it wide (SPEC-0033 Behavior
/// 13's mount puts the hero 0.8 along U), a wall, a ceiling, a ledge's block and a grab line (0.25 thick, 20 long).
pub const LADDER_SIZE: [f32; 3] = [1.6, 6.0, 0.5];
pub const CLIMB_WALL_SIZE: [f32; 3] = [6.0, 8.0, 2.0];
pub const CEILING_SIZE: [f32; 3] = [6.0, 1.0, 6.0];
pub const LEDGE_SIZE: [f32; 3] = [6.0, 5.0, 2.0];
pub const LINE_SIZE: [f32; 3] = [0.5, 0.5, 20.0];

impl ClimbKind {
    pub fn word(self) -> &'static str {
        match self {
            ClimbKind::Ladder => "ladder",
            ClimbKind::Wall | ClimbKind::Ceiling => "climbwall",
            ClimbKind::Ledge => "ledge",
            ClimbKind::Line => "grabline",
            ClimbKind::Anchor => "anchor",
        }
    }

    /// Its size when its line gives none.
    pub fn size(self) -> [f32; 3] {
        match self {
            ClimbKind::Ladder => LADDER_SIZE,
            ClimbKind::Wall => CLIMB_WALL_SIZE,
            ClimbKind::Ceiling => CEILING_SIZE,
            ClimbKind::Ledge => LEDGE_SIZE,
            ClimbKind::Line => LINE_SIZE,
            ClimbKind::Anchor => [1.0; 3],
        }
    }

    /// Whether it is a box (a ladder, wall, ceiling or ledge), which may be `solid`.
    pub fn is_box(self) -> bool {
        matches!(self, ClimbKind::Ladder | ClimbKind::Wall | ClimbKind::Ceiling | ClimbKind::Ledge)
    }
}

impl Climb {
    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = String::new();
        if self.kind == ClimbKind::Ceiling {
            s.push_str(" ceiling");
        }
        if self.solid {
            s.push_str(" solid");
        }
        if let Some(m) = self.model {
            let _ = write!(s, " model {m}");
        }
        s.trim_start().to_string()
    }

    /// Its box as a solid's, when it is `solid` (met and stood on; the app does not draw it as a solid).
    pub fn solid_box(&self) -> Option<Solid> {
        (self.solid && self.kind.is_box()).then_some(Solid { shape: Shape::Box, place: self.place, invisible: true })
    }
}

/// A climbing piece's line after its id (`word` its kind): `ceiling` (a climb wall's), `solid`, `model ID`, then its
/// place (its kind's size if none is given; an anchor's is 1 by 1 by 1).
fn read_climb(c: &mut Cursor, word: &str) -> Result<Climb, String> {
    let mut kind = match word {
        "ladder" => ClimbKind::Ladder,
        "climbwall" => ClimbKind::Wall,
        "ledge" => ClimbKind::Ledge,
        "grabline" => ClimbKind::Line,
        _ => ClimbKind::Anchor,
    };
    let (mut solid, mut model) = (false, None);
    loop {
        match c.peek_bare() {
            Some("ceiling") if matches!(kind, ClimbKind::Wall | ClimbKind::Ceiling) => {
                c.at += 1;
                kind = ClimbKind::Ceiling;
            }
            Some("solid") if kind.is_box() => {
                c.at += 1;
                solid = true;
            }
            Some("model") => {
                c.at += 1;
                model = Some(c.number("the added model's id")?);
            }
            _ => break,
        }
    }
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    let mut place = c.place()?;
    if !sized || kind == ClimbKind::Anchor {
        place.size = kind.size();
    }
    c.end()?;
    Ok(Climb { place, kind, solid, model })
}

/// A book station (docs/EDITOR-ROADMAP.md part 50): one of the game's book stations (SPEC-0035 section 6.1), holding
/// book value `book` (1 to `BOOK_MOST`; the reader opens book record `book` - 1 of SPEC-0024). It stands as the game's
/// stations stand, a kind-3 upright cylinder volume with flag word 0x0040, `size[0]` across and `size[1]` high from
/// `at` (its turn counts for nothing): while the hero or the live petpet touches it the game's Read Book prompt shows,
/// and Square opens the book.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BookStation {
    pub place: Place,
    pub book: u32,
}

/// The book values a station may hold (the 88 book records, SPEC-0024), and a station's size when its line gives none
/// (this build's own).
pub const BOOK_MOST: u32 = 88;
pub const BOOK_SIZE: [f32; 3] = [2.0, 3.0, 2.0];

impl BookStation {
    /// The game's trigger volume for it (SPEC-0035 section 6.1: kind 3, flag word 0x0040, mode 0, gate mask 0,
    /// trigger index 0).
    pub fn volume(&self) -> crate::trigger::Volume {
        let shape = crate::trigger::Shape::Cylinder { base: self.place.at, axis: [0.0, 1.0, 0.0], length: self.place.size[1], radius: self.place.size[0] * 0.5 };
        crate::trigger::Volume { kind: 3, flags: 0x0040, mask: 0, index: 0, surface: 0, shape }
    }
}

/// `BOOK`, then the place (`BOOK_SIZE` if no size is given).
fn read_book(c: &mut Cursor) -> Result<BookStation, String> {
    let book: u32 = c.number("the book (1 to 88)")?;
    if !(1..=BOOK_MOST).contains(&book) {
        return Err(format!("a book station holds book 1 to {BOOK_MOST}"));
    }
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    let mut place = c.place()?;
    if !sized {
        place.size = BOOK_SIZE;
    }
    c.end()?;
    Ok(BookStation { place, book })
}

/// A sign (part 50; this build's own piece): the user's own `text` on a board. Without `on` it is this build's plain
/// board on a post, facing along its turn (`size` scales it from a board `SIGN_BOARD` wide and high on a post
/// `SIGN_POST` high); with `on` the words go on the board of added model or scenery `on` (a sign of the disc), as the
/// Readable signs option puts an Examine sign's words on its board. Within `reach` of `at`, facing it, the game's
/// Examine prompt shows, and Square shows the words in the game's text box, as the game's own signs are examined.
#[derive(Clone, Debug, PartialEq)]
pub struct Sign {
    pub place: Place,
    pub text: String,
    pub on: Option<u32>,
    pub reach: f32,
}

/// A sign's reach when its line gives none, and the reaches allowed; its plain board's width and height and its
/// post's height (this build's own look); the most letters its words may have.
pub const SIGN_REACH: f32 = 3.0;
pub const SIGN_REACHES: (f32, f32) = (0.5, 20.0);
pub const SIGN_BOARD: [f32; 2] = [1.6, 0.9];
pub const SIGN_POST: f32 = 1.2;
pub const SIGN_TEXT_MOST: usize = 200;
/// How far above or below a sign's foot the hero may stand to examine it.
pub const SIGN_UP: f32 = 3.0;

impl Sign {
    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = quote(&self.text);
        if let Some(m) = self.on {
            let _ = write!(s, " on {m}");
        }
        if self.reach != SIGN_REACH {
            let _ = write!(s, " reach {}", self.reach);
        }
        s
    }

    /// How far across the hero's feet at `feet` are from its foot, when he is near enough to examine it.
    pub fn near(&self, feet: Vec3) -> Option<f32> {
        let at = self.place.at;
        let d = (feet[0] - at[0]).hypot(feet[2] - at[2]);
        (d <= self.reach && (feet[1] - at[1]).abs() <= SIGN_UP).then_some(d)
    }
}

/// `"TEXT" [on ID] [reach R]`, then the place.
fn read_sign(c: &mut Cursor) -> Result<Sign, String> {
    let text = c.quoted("the sign's words")?;
    if text.trim().is_empty() {
        return Err("a sign needs some words".into());
    }
    if text.chars().count() > SIGN_TEXT_MOST {
        return Err(format!("a sign's words are at most {SIGN_TEXT_MOST} letters"));
    }
    let (mut on, mut reach) = (None, SIGN_REACH);
    loop {
        match c.peek_bare() {
            Some("on") => {
                c.at += 1;
                on = Some(c.number("the added model's id")?);
            }
            Some("reach") => {
                c.at += 1;
                reach = c.float("the reach")?;
                if !(SIGN_REACHES.0..=SIGN_REACHES.1).contains(&reach) {
                    return Err(format!("a sign's reach is {} to {}", SIGN_REACHES.0, SIGN_REACHES.1));
                }
            }
            _ => break,
        }
    }
    let place = c.place()?;
    c.end()?;
    Ok(Sign { place, text, on, reach })
}

/// The six button-prompt slots by their word (SPEC-0023 section 30's slots 0 to 5).
pub const PROMPT_BUTTONS: [&str; 6] = ["l1", "l2", "r1", "r2", "square", "cross"];
/// The most letters a prompt's words may have (this build's own).
pub const PROMPT_WORDS_MOST: usize = 40;
/// A message's seconds when its action gives none, and the seconds allowed; a prompt's seconds allowed.
pub const MESSAGE_SECONDS: f32 = 4.0;
pub const MESSAGE_SECONDS_RANGE: (f32, f32) = (0.5, 60.0);
pub const PROMPT_SECONDS_RANGE: (f32, f32) = (0.1, 600.0);

/// A prompt's words: not empty, at most `PROMPT_WORDS_MOST` letters.
fn prompt_words(c: &mut Cursor) -> Result<String, String> {
    let w = c.quoted("the prompt's words")?;
    if w.trim().is_empty() {
        return Err("a prompt needs some words".into());
    }
    if w.chars().count() > PROMPT_WORDS_MOST {
        return Err(format!("a prompt's words are at most {PROMPT_WORDS_MOST} letters"));
    }
    Ok(w)
}

/// Falls (this build's own piece): a sheet of water running down from the top of its box's back (its local -z, at
/// height `size[1]`) to the bottom of its front, `size[0]` wide (a small depth makes it upright), its picture flowing
/// down it at `speed` units a second. `look PACK` gives it disc world PACK's water (as `Water::look`), else it is this
/// build's own white water. `sound` is a looping sound at its middle, played as a point's. It is a look only: nothing
/// stands on it or swims in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub place: Place,
    pub look: Option<u32>,
    pub speed: f32,
    pub sound: Option<PointSound>,
}

/// A fall's speed when its line leaves it out, and the speeds allowed (units a second).
pub const FALL_SPEED: f32 = 8.0;
pub const FALL_SPEEDS: (f32, f32) = (0.0, 100.0);

impl Fall {
    /// The middles of its top edge and its bottom edge, in the world.
    pub fn ends(&self) -> (Vec3, Vec3) {
        let [_, h, d] = self.place.size;
        (self.place.point([0.0, h, -d * 0.5]), self.place.point([0.0, 0.0, d * 0.5]))
    }

    /// Where its sound plays from: the middle of the sheet.
    pub fn middle(&self) -> Vec3 {
        let (a, b) = self.ends();
        mul(add(a, b), 0.5)
    }
}

/// A hazard (docs/EDITOR-ROADMAP.md part 34): a box or cylinder area that does what its words say to the hero inside
/// it, as the game's level-script hazards do (SPEC-0057; the engine has no hazard volume, so this build's piece stands
/// for a trigger and its callback). Each run starts as a trigger's callback starts (SPEC-0057 Behavior 1A: not again
/// while the last run goes on): `hurt N` (DamageHero: the game's hit with no attacker, its cue and flinch, no floor),
/// `knock K` (the hit pushes him from its middle, as an enemy's knockback), `status NAME [SECONDS]` (SetHeroStatus,
/// through the hero's own status method with its immunities and default lengths), then one of `kill` (KillCurrentHero:
/// the game's death and its game over), `kill POINT` (module 1091's kill branch: down for 1 s, then moved to the point
/// standing, his health as it was), `deadly hot|water|plain [POINT]` (the game's deadly ground: its death clip and
/// effect, then 1.5 s on the respawn at the point or the checkpoint, losing up to 5 HP; SPEC-0055 8A) or `drop POINT`
/// (moved to the point and falling from there, as an area's arrival from above). A run waits `wait` seconds before
/// the next can start (0: every tick; 0.5 if not given, module 1091's) or, `once`, until the hero has left (the
/// sweep of module 1091). `cycle ON OFF [START]`: it works ON seconds of every ON + OFF, from START seconds into the
/// visit (the vents and timed hazards of SPEC-0057 5A and 5B). `swing DEGREES SECONDS`: it swings like a pendulum
/// from the middle of its top about its own x axis, DEGREES each way, once there and back in SECONDS (this build's
/// own: the game's swinging hazards are animated objects). `model ID`: an added model carried by its swing and shown
/// only while it works. `off`: switched off until a `hazard ID` action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub place: Place,
    pub cylinder: bool,
    pub hurt: u32,
    pub knock: f32,
    /// The status code (status.rs) and its seconds (-1: the hero's default length; 0 ends it).
    pub status: Option<(u8, i32)>,
    pub end: Option<HazardEnd>,
    /// Seconds a run waits before the next can start; None: once a visit to its area.
    pub wait: Option<f32>,
    /// On seconds, off seconds and the start, in seconds into the visit.
    pub cycle: Option<[f32; 3]>,
    /// Degrees each way and the seconds of one swing there and back.
    pub swing: Option<[f32; 2]>,
    pub model: Option<u32>,
    pub off: bool,
}

/// How a hazard ends the hero's stay, if it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HazardEnd {
    /// KillCurrentHero; with a point, moved there standing 1 s on (module 1091's kill branch).
    Kill(Option<u32>),
    /// The game's deadly ground with this surface word (2 hot, 8 water, 0 plain), the respawn at the point or (None)
    /// the checkpoint.
    Deadly { surface: u16, to: Option<u32> },
    /// Moved to the point and the long fall begins.
    Drop(u32),
}

/// A hazard's run's wait when its line doesn't say (module 1091's 0.5 s), and its area's size.
pub const HAZARD_WAIT: f32 = 0.5;
pub const HAZARD_SIZE: [f32; 3] = [4.0, 3.0, 4.0];
/// The most a hit takes, the push allowed, the seconds a run may wait, a status may last, a cycle's parts and a swing.
pub const HAZARD_HURT_MOST: u32 = 9999;
pub const HAZARD_KNOCKS: (f32, f32) = (0.0, 10.0);
pub const HAZARD_WAITS: (f32, f32) = (0.0, 600.0);
pub const STATUS_SECONDS_MOST: i32 = 3600;
pub const CYCLE_SECONDS: (f32, f32) = (0.05, 600.0);
pub const SWING_DEGREES: (f32, f32) = (0.0, 180.0);
pub const SWING_SECONDS: (f32, f32) = (0.1, 60.0);

/// The hero's statuses a level can set, by name (status.rs's codes; SPEC-0036 Status timers). Confusion (6) and the
/// poison attack (11) are left out: the hero's method ignores them.
pub const STATUS_NAMES: [(&str, u8); 12] = [
    ("stun", 0),
    ("curse", 1),
    ("poison", 2),
    ("slow", 3),
    ("strength", 4),
    ("speed", 5),
    ("fire", 7),
    ("nocurse", 8),
    ("nopoison", 9),
    ("noslow", 10),
    ("regen", 12),
    ("magic", 13),
];

/// The Motes' elements by name (part 47), by kind: 0 none, then SPEC-0021 Motes and elements' kinds 1 to 7, each by
/// a word of its label. A breakable's element class (SPEC-0048 +0x5E) is 0 (`any`) or 1 to 6; the `mote` test's
/// kind 0 is an empty word (`none`).
pub const ELEMENTS: [&str; 8] = ["any", "fire", "leaf", "light", "water", "wind", "shadow", "nova"];
/// The Motes (SPEC-0021 Motes and elements: item ids 160 to 173).
pub const MOTES: (u32, u32) = (160, 173);
/// A hero's three Mote words (SPEC-0021 Equipment slots) by name: 0 the armour Mote, 1 the shield Mote, 2 the weapon
/// Mote.
pub const MOTE_WORDS: [&str; 3] = ["armour", "shield", "weapon"];
/// The swap modes a level can set, by name (SPEC-0053 3.1: 0 Tor only, 1 Roberta only, 2 either, 3 neither).
pub const SWAP_WORDS: [&str; 4] = ["tor", "roberta", "free", "locked"];
/// The most charge a `charge` action adds or uses at once.
pub const CHARGE_MOST: i32 = 9999;

pub fn is_mote(id: u32) -> bool {
    (MOTES.0..=MOTES.1).contains(&id)
}

/// An element's kind by its word (`any` and `none` are 0).
pub fn element_kind(w: &str) -> Option<u8> {
    if w == "none" {
        return Some(0);
    }
    ELEMENTS.iter().position(|e| *e == w).map(|k| k as u8)
}

pub fn element_name(k: u8) -> &'static str {
    ELEMENTS.get(k as usize).copied().unwrap_or("any")
}

pub fn status_name(code: u8) -> &'static str {
    STATUS_NAMES.iter().find(|s| s.1 == code).map_or("poison", |s| s.0)
}

pub fn status_code(name: &str) -> Option<u8> {
    STATUS_NAMES.iter().find(|s| s.0 == name).map(|s| s.1)
}

/// A deadly hazard's surfaces by name: the surface word that picks the game's death clip and effect (SPEC-0055 8A).
pub const SURFACES: [(&str, u16); 3] = [("hot", 2), ("water", 8), ("plain", 0)];

pub fn surface_name(surface: u16) -> &'static str {
    SURFACES.iter().find(|s| s.1 == surface).map_or("plain", |s| s.0)
}

/// Whole ticks in some seconds (60 a second).
fn ticks_of(seconds: f32) -> u64 {
    (seconds.max(0.0) * 60.0).round() as u64
}

impl Hazard {
    /// Whether it works on tick `tick` of the visit (its cycle; whether it is switched on is play's).
    pub fn working(&self, tick: u64) -> bool {
        let Some([on, off, start]) = self.cycle else { return true };
        let (on, period, start) = (ticks_of(on), ticks_of(on) + ticks_of(off), ticks_of(start));
        if period == 0 {
            return true;
        }
        tick >= start && (tick - start) % period < on
    }

    /// Its swing's angle in degrees on tick `tick` of the visit.
    pub fn angle(&self, tick: u64) -> f32 {
        let Some([degrees, seconds]) = self.swing else { return 0.0 };
        degrees * (std::f32::consts::TAU * tick as f32 / 60.0 / seconds.max(SWING_SECONDS.0)).sin()
    }

    /// A place carried by its swing on tick `tick`: turned about its own x axis through the middle of its top.
    pub fn swung(&self, p: &Place, tick: u64) -> Place {
        let a = self.angle(tick);
        if a == 0.0 {
            return *p;
        }
        let pivot = self.place.point([0.0, self.place.size[1], 0.0]);
        let k = self.place.axes()[0];
        let r = |v: Vec3| rotate(v, k, a.to_radians());
        let at = add(pivot, r(sub(p.at, pivot)));
        let [x, y, z] = p.axes().map(r);
        let [sx, sy, sz] = p.size;
        Place::from_matrix(&[x[0] * sx, x[1] * sx, x[2] * sx, 0.0, y[0] * sy, y[1] * sy, y[2] * sy, 0.0, z[0] * sz, z[1] * sz, z[2] * sz, 0.0, at[0], at[1], at[2], 1.0])
    }

    /// Whether a point (the hero's feet) is in its area on tick `tick` of the visit, swung.
    pub fn contains(&self, tick: u64, point: Vec3) -> bool {
        in_area(self.cylinder, &self.swung(&self.place, tick), point)
    }

    /// The points it names.
    pub fn points(&self) -> Vec<u32> {
        match self.end {
            Some(HazardEnd::Kill(Some(p)) | HazardEnd::Deadly { to: Some(p), .. } | HazardEnd::Drop(p)) => vec![p],
            _ => Vec::new(),
        }
    }
}

/// What a hazard does to the hero on a tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HazardHit {
    pub hurt: u32,
    pub knock: f32,
    pub status: Option<(u8, i32)>,
    pub kill: bool,
    pub drop: Option<u32>,
    /// `kill POINT`'s move to the point, a second after its kill.
    pub moved: Option<u32>,
}

/// One hazard's runs in play (SPEC-0057 Behavior 1A, each run as a trigger callback's): a run starts on a tick the
/// hero is in its area while it works and no run of it goes on. It ends `wait` seconds later, so the next can start
/// the tick after (a hero who stays is hit every wait x 60 + 1 ticks: 2 HP every 31 ticks with module 1091's 0.5 s),
/// or (`once`) when the hero has left, or (`kill POINT`) with the move to the point 60 ticks after the kill. A deadly
/// hazard has no runs: it is ground (play's ground rules).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HazardRun {
    busy: Option<Busy>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Busy {
    Until(u64),
    Inside,
    Move(u64, u32),
}

impl HazardRun {
    /// One tick of the visit: `inside` whether the hero's feet are in its area, `on` whether it is switched on and
    /// working.
    pub fn step(&mut self, h: &Hazard, tick: u64, inside: bool, on: bool) -> Option<HazardHit> {
        match self.busy {
            Some(Busy::Until(t)) if tick > t => self.busy = None,
            Some(Busy::Inside) if !inside => self.busy = None,
            Some(Busy::Move(t, p)) if tick >= t => {
                self.busy = None;
                return Some(HazardHit { moved: Some(p), ..HazardHit::default() });
            }
            _ => {}
        }
        if self.busy.is_some() || !inside || !on || matches!(h.end, Some(HazardEnd::Deadly { .. })) {
            return None;
        }
        let mut hit = HazardHit { hurt: h.hurt, knock: h.knock, status: h.status, ..HazardHit::default() };
        match h.end {
            Some(HazardEnd::Kill(to)) => {
                hit.kill = true;
                if let Some(p) = to {
                    self.busy = Some(Busy::Move(tick + 60, p));
                    return Some(hit);
                }
            }
            Some(HazardEnd::Drop(p)) => hit.drop = Some(p),
            _ => {}
        }
        self.busy = Some(match h.wait {
            None => Busy::Inside,
            Some(w) => Busy::Until(tick + ticks_of(w)),
        });
        Some(hit)
    }

    /// Whether a run goes on.
    pub fn busy(&self) -> bool {
        self.busy.is_some()
    }
}

/// A mover (docs/EDITOR-ROADMAP.md part 45; this build's own, as its motions and words are: the game moves its
/// platforms, lifts and doors by its placed objects' recorded clips, SPEC-0028 section 7.1): it carries `things` (added
/// models and scenery copies, solids and effects) from where their lines put them along one motion of its own frame
/// (its place's turn; its size is unused): `slide X Y Z` (along its own x, y and z, there in `seconds`), `turn
/// DEGREES` (about its own up axis through its place) or `swing DEGREES` (a pendulum about its own x axis through its
/// place, DEGREES each way, there and back in `seconds`). It goes back and forth, waiting `pause` seconds at each end;
/// `loop`: from its end it starts again at its start (a turn keeps turning); `once`: it goes to its end and stays
/// there (a `mover ID back` takes it back). `smooth` eases each way in and out. `off`: it starts stopped, until a
/// `mover ID start`. The hero standing on a thing it carries is carried along (play's riding).
#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    pub place: Place,
    pub motion: MoverMotion,
    pub seconds: f32,
    pub cycle: MoverCycle,
    pub pause: f32,
    pub smooth: bool,
    pub things: Vec<u32>,
    pub off: bool,
}

/// A mover's motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoverMotion {
    Slide([f32; 3]),
    Turn(f32),
    Swing(f32),
}

/// How a mover goes on at its ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoverCycle {
    /// Back and forth (its line says neither `loop` nor `once`).
    Back,
    Loop,
    Once,
}

/// A mover's seconds one way, its pause, the farthest a slide goes and the most a turn turns.
pub const MOVER_SECONDS: (f32, f32) = (0.1, 600.0);
pub const MOVER_PAUSE_MOST: f32 = 600.0;
pub const MOVER_REACH: f32 = 1000.0;
pub const MOVER_TURN_MOST: f32 = 3600.0;

/// Where a mover's motion puts things at a point of it: moved by a vector, or turned about an axis through a point
/// (radians).
enum Moved {
    Shift(Vec3),
    Turn(Vec3, Vec3, f32),
}

/// A place turned by `angle` radians about axis `k` through `pivot`.
pub(crate) fn turned(p: &Place, pivot: Vec3, k: Vec3, angle: f32) -> Place {
    let r = |v: Vec3| rotate(v, k, angle);
    let at = add(pivot, r(sub(p.at, pivot)));
    let [x, y, z] = p.axes().map(r);
    let [sx, sy, sz] = p.size;
    Place::from_matrix(&[x[0] * sx, x[1] * sx, x[2] * sx, 0.0, y[0] * sy, y[1] * sy, y[2] * sy, 0.0, z[0] * sz, z[1] * sz, z[2] * sz, 0.0, at[0], at[1], at[2], 1.0])
}

impl Mover {
    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = match self.motion {
            MoverMotion::Slide([x, y, z]) => format!("slide {x} {y} {z} {}", self.seconds),
            MoverMotion::Turn(d) => format!("turn {d} {}", self.seconds),
            MoverMotion::Swing(d) => format!("swing {d} {}", self.seconds),
        };
        match self.cycle {
            MoverCycle::Back => {}
            MoverCycle::Loop => s.push_str(" loop"),
            MoverCycle::Once => s.push_str(" once"),
        }
        if self.pause > 0.0 {
            let _ = write!(s, " pause {}", self.pause);
        }
        if self.smooth {
            s.push_str(" smooth");
        }
        if !self.things.is_empty() {
            s.push_str(" things");
            for t in &self.things {
                let _ = write!(s, " {t}");
            }
        }
        if self.off {
            s.push_str(" off");
        }
        s
    }

    /// Its ticks one way (a swing's: there and back), at 60 a second.
    pub fn ticks(&self) -> u32 {
        ((self.seconds * 60.0).round() as u32).max(1)
    }

    /// Whether it goes round rather than to an end: a swing, or a `loop`.
    pub fn wraps(&self) -> bool {
        matches!(self.motion, MoverMotion::Swing(_)) || self.cycle == MoverCycle::Loop
    }

    /// Its run as the world loads: at its start, going unless `off`.
    pub fn run(&self) -> MoverRun {
        MoverRun { on: !self.off, ..MoverRun::default() }
    }

    /// One tick (1/60 s) of its run.
    pub fn step(&self, r: &mut MoverRun) {
        if !r.on {
            return;
        }
        if r.hold > 0 {
            r.hold -= 1;
            return;
        }
        let n = self.ticks();
        if self.wraps() {
            let d = if let MoverMotion::Turn(d) = self.motion { d } else { 0.0 };
            if r.back {
                if r.tick == 0 {
                    r.tick = n;
                    r.laps = (r.laps - d).rem_euclid(360.0);
                }
                r.tick -= 1;
            } else {
                r.tick += 1;
                if r.tick >= n {
                    r.tick = 0;
                    r.laps = (r.laps + d).rem_euclid(360.0);
                }
            }
            return;
        }
        r.tick = if r.back { r.tick.saturating_sub(1) } else { (r.tick + 1).min(n) };
        if (r.back && r.tick == 0) || (!r.back && r.tick >= n) {
            match self.cycle {
                MoverCycle::Once => r.on = false,
                _ => {
                    r.back = !r.back;
                    r.hold = (self.pause * 60.0).round() as u32;
                }
            }
        }
    }

    /// A `mover ID start|stop|back` on its run.
    pub fn act(&self, r: &mut MoverRun, go: MoverDo) {
        match go {
            MoverDo::Start => {
                r.on = true;
                if self.cycle == MoverCycle::Once {
                    r.back = false;
                }
            }
            MoverDo::Stop => r.on = false,
            MoverDo::Back => {
                r.on = true;
                r.hold = 0;
                r.back = if self.cycle == MoverCycle::Once { true } else { !r.back };
            }
        }
    }

    /// The ticks until it gets to the end it is going to (with a pause it is held in); None when it goes round, or
    /// stands still.
    pub fn left(&self, r: &MoverRun) -> Option<u32> {
        if self.wraps() || !r.on {
            return None;
        }
        Some(r.hold + if r.back { r.tick } else { self.ticks().saturating_sub(r.tick) })
    }

    /// How far along its motion it is (0 its start, 1 its end; a swing's part of the way there and back).
    pub fn along(&self, r: &MoverRun) -> f32 {
        r.tick as f32 / self.ticks() as f32
    }

    fn moved(&self, u: f32, laps: f32) -> Moved {
        let e = if self.smooth { (1.0 - (std::f32::consts::PI * u).cos()) * 0.5 } else { u };
        let [x, y, z] = self.place.axes();
        match self.motion {
            MoverMotion::Slide(v) => Moved::Shift(mul(add(mul(x, v[0]), add(mul(y, v[1]), mul(z, v[2]))), e)),
            MoverMotion::Turn(d) => Moved::Turn(self.place.at, y, (laps + d * e).to_radians()),
            MoverMotion::Swing(d) => Moved::Turn(self.place.at, x, (d * (std::f32::consts::TAU * u).sin()).to_radians()),
        }
    }

    /// A thing's place `rest` (where its line puts it) carried to `u` of the way along (`laps`: a looping turn's
    /// whole laps, in degrees).
    pub fn place_at(&self, u: f32, laps: f32, rest: &Place) -> Place {
        match self.moved(u, laps) {
            Moved::Shift(d) => Place { at: add(rest.at, d), ..*rest },
            Moved::Turn(pivot, k, a) => turned(rest, pivot, k, a),
        }
    }

    /// A point carried as `place_at` carries a place.
    pub fn point_at(&self, u: f32, laps: f32, p: Vec3) -> Vec3 {
        match self.moved(u, laps) {
            Moved::Shift(d) => add(p, d),
            Moved::Turn(pivot, k, a) => add(pivot, rotate(sub(p, pivot), k, a)),
        }
    }

    /// A thing's place `rest` where the run has carried it now.
    pub fn carry(&self, r: &MoverRun, rest: &Place) -> Place {
        self.place_at(self.along(r), r.laps, rest)
    }
}

/// A mover's run in play: the ticks along from its start (0 to its `ticks`), whether it is going back toward its
/// start, the ticks it is still held at an end, whether it goes at all, and a looping turn's whole laps (degrees,
/// 0 to 360).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoverRun {
    pub tick: u32,
    pub back: bool,
    pub hold: u32,
    pub on: bool,
    pub laps: f32,
}

/// A mover's line after its id: its motion and seconds, `loop` or `once`, `pause P`, `smooth`, `things ID ...`,
/// `off`, then its place (its size is always 1).
fn read_mover(c: &mut Cursor) -> Result<Mover, String> {
    let motion = match c.bare("slide, turn or swing")?.as_str() {
        "slide" => {
            let v = c.three("the way it slides (X Y Z)")?;
            if v == [0.0; 3] || v.iter().any(|x| x.abs() > MOVER_REACH) {
                return Err(format!("a slide goes somewhere, at most {MOVER_REACH} along each axis"));
            }
            MoverMotion::Slide(v)
        }
        "turn" => {
            let d = c.float("the degrees it turns")?;
            if d == 0.0 || d.abs() > MOVER_TURN_MOST {
                return Err(format!("a turn is some degrees, at most {MOVER_TURN_MOST} either way"));
            }
            MoverMotion::Turn(d)
        }
        "swing" => {
            let d = c.float("the degrees it swings each way")?;
            if !(d > 0.0 && d <= 180.0) {
                return Err("a swing goes above 0 and up to 180 degrees each way".into());
            }
            MoverMotion::Swing(d)
        }
        w => return Err(format!("a mover slides, turns or swings, not \"{w}\"")),
    };
    let seconds = c.float("the seconds")?;
    if !(MOVER_SECONDS.0..=MOVER_SECONDS.1).contains(&seconds) {
        return Err(format!("a mover takes {} to {} seconds", MOVER_SECONDS.0, MOVER_SECONDS.1));
    }
    let mut m = Mover { place: Place::default(), motion, seconds, cycle: MoverCycle::Back, pause: 0.0, smooth: false, things: Vec::new(), off: false };
    loop {
        match c.peek_bare() {
            Some("loop") => {
                c.at += 1;
                m.cycle = MoverCycle::Loop;
            }
            Some("once") => {
                c.at += 1;
                m.cycle = MoverCycle::Once;
            }
            Some("pause") => {
                c.at += 1;
                m.pause = c.float("the pause")?;
                if !(0.0..=MOVER_PAUSE_MOST).contains(&m.pause) {
                    return Err(format!("a mover pauses 0 to {MOVER_PAUSE_MOST} seconds"));
                }
            }
            Some("smooth") => {
                c.at += 1;
                m.smooth = true;
            }
            Some("things") => {
                c.at += 1;
                m.things = read_ids(c, "the things' ids")?;
            }
            Some("off") => {
                c.at += 1;
                m.off = true;
            }
            _ => break,
        }
    }
    if matches!(m.motion, MoverMotion::Swing(_)) && (m.cycle != MoverCycle::Back || m.pause > 0.0 || m.smooth) {
        return Err("a swing goes to and fro by itself: no loop, once, pause or smooth".into());
    }
    if m.things.is_empty() {
        return Err("a mover needs the things it carries (things ID ID ...)".into());
    }
    m.place = c.place()?;
    m.place.size = [1.0; 3];
    c.end()?;
    Ok(m)
}

/// A puzzle piece (docs/EDITOR-ROADMAP.md part 53): one of the game's push blocks (SPEC-0048 Movable blocks), a
/// pressure plate, a hit switch, a statue Square turns (as SPEC-0041's 1353 statues turn), a gate that opens and
/// shuts, or a reaction object (SPEC-0048's kind-5 group: an idle look looped, a reaction played once when it is set
/// off). The pieces and their words are this build's own; what each does in play says where it is the game's.
#[derive(Clone, Debug, PartialEq)]
pub struct Puzzle {
    pub place: Place,
    pub kind: PuzzleKind,
    /// The added model drawn for it (a block's or gate's carried with it, a statue's turned with it, a plate's or
    /// switch's shown while it is off, a reaction's idle look); without one it is drawn plain (this build's look).
    pub model: Option<u32>,
    /// A plate's or switch's added model shown instead while it is on; a reaction's look while it reacts.
    pub other: Option<u32>,
}

/// What a puzzle piece is, with its own settings.
#[derive(Clone, Debug, PartialEq)]
pub enum PuzzleKind {
    /// A push block: `room W D` is the box (W along x, D along z, about where its line puts it) its pushes keep it
    /// in, as the game's footprint patch keeps its blocks (SPEC-0048 Push start step 2); None: pushed anywhere.
    Block { room: Option<[f32; 2]> },
    /// A pressure plate: pressed by the hero, the blocks or both; `stays` on once pressed.
    Plate { by: Press, stays: bool },
    /// A hit switch: each blow flips it; `stays` on once on.
    Switch { stays: bool },
    /// A statue Square turns `step` degrees a press, turned `start` degrees from its place's facing as the world
    /// starts.
    Statue { start: f32, step: f32 },
    /// A gate: opened by sinking its box its own height (`way` None), sliding it (along its own axes) or swinging it
    /// about its left edge, over `seconds`; `open` as the world starts; `by` the plates, hit switches and statues
    /// that open it while all of them are on (and shut it when one goes off).
    Gate { way: Option<GateWay>, seconds: f32, open: bool, by: Vec<u32> },
    /// A reaction object: a blow on its box (or a `react` action) sets it off, its reaction clip played at `speed`.
    Reaction { speed: f32 },
}

/// What presses a plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Both,
    Hero,
    Blocks,
}

/// How a gate opens (its default: it sinks its own height).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GateWay {
    Slide([f32; 3]),
    Swing(f32),
}

/// The puzzle pieces' line words, in the + menu's order.
pub const PUZZLE_WORDS: [&str; 6] = ["block", "plate", "hitswitch", "statue", "gate", "reaction"];
/// Their sizes when a line gives none.
pub const BLOCK_SIZE: [f32; 3] = [2.0, 2.0, 2.0];
pub const PLATE_SIZE: [f32; 3] = [2.0, 0.2, 2.0];
pub const HIT_SWITCH_SIZE: [f32; 3] = [0.8, 1.8, 0.8];
pub const STATUE_SIZE: [f32; 3] = [1.4, 3.0, 1.4];
pub const GATE_SIZE: [f32; 3] = [4.0, 4.0, 0.5];
pub const REACTION_SIZE: [f32; 3] = [2.0, 2.0, 2.0];
/// A statue's turn a press (SPEC-0041 1353: 45 degrees), and a gate's seconds, when the line gives none.
pub const STATUE_STEP: f32 = 45.0;
pub const GATE_SECONDS: f32 = 1.5;
/// A block's size and height, and a room's sides, at most.
pub const BLOCK_MOST: f32 = 20.0;
pub const ROOM_MOST: f32 = 1000.0;

impl PuzzleKind {
    /// Its line's word.
    pub fn word(&self) -> &'static str {
        match self {
            PuzzleKind::Block { .. } => "block",
            PuzzleKind::Plate { .. } => "plate",
            PuzzleKind::Switch { .. } => "hitswitch",
            PuzzleKind::Statue { .. } => "statue",
            PuzzleKind::Gate { .. } => "gate",
            PuzzleKind::Reaction { .. } => "reaction",
        }
    }

    /// Its size when its line gives none.
    pub fn size(&self) -> [f32; 3] {
        match self {
            PuzzleKind::Block { .. } => BLOCK_SIZE,
            PuzzleKind::Plate { .. } => PLATE_SIZE,
            PuzzleKind::Switch { .. } => HIT_SWITCH_SIZE,
            PuzzleKind::Statue { .. } => STATUE_SIZE,
            PuzzleKind::Gate { .. } => GATE_SIZE,
            PuzzleKind::Reaction { .. } => REACTION_SIZE,
        }
    }

    /// A new one of the kind its word names, with its settings' defaults.
    pub fn of_word(word: &str) -> Option<PuzzleKind> {
        Some(match word {
            "block" => PuzzleKind::Block { room: None },
            "plate" => PuzzleKind::Plate { by: Press::Both, stays: false },
            "hitswitch" => PuzzleKind::Switch { stays: false },
            "statue" => PuzzleKind::Statue { start: 0.0, step: STATUE_STEP },
            "gate" => PuzzleKind::Gate { way: None, seconds: GATE_SECONDS, open: false, by: Vec::new() },
            "reaction" => PuzzleKind::Reaction { speed: 1.0 },
            _ => return None,
        })
    }

    /// Whether it is on or off as a switch (a plate, a hit switch or a statue), which gates' `by` and `switch` tests
    /// name.
    pub fn is_switch(&self) -> bool {
        matches!(self, PuzzleKind::Plate { .. } | PuzzleKind::Switch { .. } | PuzzleKind::Statue { .. })
    }
}

impl Puzzle {
    /// Its settings as its line writes them between its id and its place.
    pub fn settings(&self) -> String {
        let mut s = String::new();
        match &self.kind {
            PuzzleKind::Reaction { speed } => {
                if let Some(m) = self.model {
                    let _ = write!(s, " idle {m}");
                }
                if let Some(m) = self.other {
                    let _ = write!(s, " react {m}");
                }
                if *speed != 1.0 {
                    let _ = write!(s, " speed {speed}");
                }
                return s.trim_start().to_string();
            }
            _ => {
                if let Some(m) = self.model {
                    let _ = write!(s, " model {m}");
                }
                if let Some(m) = self.other {
                    let _ = write!(s, " on {m}");
                }
            }
        }
        match &self.kind {
            PuzzleKind::Block { room: Some([w, d]) } => {
                let _ = write!(s, " room {w} {d}");
            }
            PuzzleKind::Plate { by, stays } => {
                match by {
                    Press::Both => {}
                    Press::Hero => s.push_str(" hero"),
                    Press::Blocks => s.push_str(" blocks"),
                }
                if *stays {
                    s.push_str(" stays");
                }
            }
            PuzzleKind::Switch { stays: true } => s.push_str(" stays"),
            PuzzleKind::Statue { start, step } => {
                if *start != 0.0 {
                    let _ = write!(s, " start {start}");
                }
                if *step != STATUE_STEP {
                    let _ = write!(s, " step {step}");
                }
            }
            PuzzleKind::Gate { way, seconds, open, by } => {
                match way {
                    None => {}
                    Some(GateWay::Slide([x, y, z])) => {
                        let _ = write!(s, " slide {x} {y} {z}");
                    }
                    Some(GateWay::Swing(d)) => {
                        let _ = write!(s, " swing {d}");
                    }
                }
                if *seconds != GATE_SECONDS {
                    let _ = write!(s, " seconds {seconds}");
                }
                if *open {
                    s.push_str(" open");
                }
                if !by.is_empty() {
                    s.push_str(" by");
                    for b in by {
                        let _ = write!(s, " {b}");
                    }
                }
            }
            _ => {}
        }
        s.trim_start().to_string()
    }

    /// Its box as an invisible wall's, met and stood on (the app draws the pieces themselves): a gate's (carried by its
    /// mover), a statue's and a hit switch's.
    pub fn solid(&self) -> Option<Solid> {
        matches!(self.kind, PuzzleKind::Gate { .. } | PuzzleKind::Statue { .. } | PuzzleKind::Switch { .. }).then_some(Solid { shape: Shape::Box, place: self.place, invisible: true })
    }

    /// A gate's opening as a `once` mover's (part 45) carrying `things` (its box, by the gate's own id, and its
    /// model): sunk its height, slid or swung about its left edge, smoothly, stopped shut (`gate_run` sets it open).
    pub fn gate_mover(&self, things: Vec<u32>) -> Option<Mover> {
        let PuzzleKind::Gate { way, seconds, .. } = &self.kind else { return None };
        let [w, h, _] = self.place.size;
        let mut place = Place { size: [1.0; 3], ..self.place };
        let motion = match way {
            None => MoverMotion::Slide([0.0, -h, 0.0]),
            Some(GateWay::Slide(v)) => MoverMotion::Slide(*v),
            Some(GateWay::Swing(d)) => {
                place.at = self.place.point([-w * 0.5, 0.0, 0.0]);
                MoverMotion::Turn(*d)
            }
        };
        Some(Mover { place, motion, seconds: *seconds, cycle: MoverCycle::Once, pause: 0.0, smooth: true, things, off: true })
    }

    /// A gate's mover's run as the world starts: shut, or (`open`) all the way open.
    pub fn gate_run(&self, m: &Mover) -> MoverRun {
        match self.kind {
            PuzzleKind::Gate { open: true, .. } => MoverRun { tick: m.ticks(), on: false, ..MoverRun::default() },
            _ => m.run(),
        }
    }

    /// A block's size S (its sides) and height H.
    pub fn block_size(&self) -> (f32, f32) {
        (self.place.size[0], self.place.size[1])
    }
}

/// A puzzle piece's line after its id (`word` its kind): its settings (`PuzzleKind`'s), then its place (its kind's
/// size if none is given; a block's turn is left out and its depth is its width).
fn read_puzzle(c: &mut Cursor, word: &str) -> Result<Puzzle, String> {
    let mut kind = PuzzleKind::of_word(word).ok_or_else(|| format!("\"{word}\" isn't a puzzle piece"))?;
    let (mut model, mut other) = (None, None);
    let reaction = matches!(kind, PuzzleKind::Reaction { .. });
    loop {
        let w = c.peek_bare().map(str::to_string);
        match (w.as_deref(), &mut kind) {
            (Some("model"), _) if !reaction => {
                c.at += 1;
                model = Some(c.number("the added model's id")?);
            }
            (Some("on"), PuzzleKind::Plate { .. } | PuzzleKind::Switch { .. }) => {
                c.at += 1;
                other = Some(c.number("the added model shown while it is on")?);
            }
            (Some("idle"), PuzzleKind::Reaction { .. }) => {
                c.at += 1;
                model = Some(c.number("the idle look's added model")?);
            }
            (Some("react"), PuzzleKind::Reaction { .. }) => {
                c.at += 1;
                other = Some(c.number("the reaction's added model")?);
            }
            (Some("speed"), PuzzleKind::Reaction { speed }) => {
                c.at += 1;
                *speed = c.float("the reaction's speed")?;
                if !(*speed > 0.0 && *speed <= 10.0) {
                    return Err("a reaction's speed is above 0, at most 10".into());
                }
            }
            (Some("room"), PuzzleKind::Block { room }) => {
                c.at += 1;
                let (w, d) = (c.float("the room's width")?, c.float("the room's depth")?);
                if !(w > 0.0 && d > 0.0 && w <= ROOM_MOST && d <= ROOM_MOST) {
                    return Err(format!("a block's room is above 0 and at most {ROOM_MOST} each way"));
                }
                *room = Some([w, d]);
            }
            (Some("hero"), PuzzleKind::Plate { by, .. }) => {
                c.at += 1;
                *by = Press::Hero;
            }
            (Some("blocks"), PuzzleKind::Plate { by, .. }) => {
                c.at += 1;
                *by = Press::Blocks;
            }
            (Some("stays"), PuzzleKind::Plate { stays, .. } | PuzzleKind::Switch { stays }) => {
                c.at += 1;
                *stays = true;
            }
            (Some("start"), PuzzleKind::Statue { start, .. }) => {
                c.at += 1;
                *start = c.float("the statue's start (degrees)")?;
                if start.abs() > 3600.0 {
                    return Err("a statue's start is -3600 to 3600 degrees".into());
                }
            }
            (Some("step"), PuzzleKind::Statue { step, .. }) => {
                c.at += 1;
                *step = c.float("the statue's turn a press (degrees)")?;
                if *step == 0.0 || step.abs() > 360.0 {
                    return Err("a statue turns -360 to 360 degrees a press, not 0".into());
                }
            }
            (Some("slide"), PuzzleKind::Gate { way, .. }) => {
                c.at += 1;
                let v = c.three("the way it slides (X Y Z)")?;
                if v == [0.0; 3] || v.iter().any(|x| x.abs() > MOVER_REACH) {
                    return Err(format!("a gate slides somewhere, at most {MOVER_REACH} each way"));
                }
                *way = Some(GateWay::Slide(v));
            }
            (Some("swing"), PuzzleKind::Gate { way, .. }) => {
                c.at += 1;
                let d = c.float("how far it swings (degrees)")?;
                if d == 0.0 || d.abs() > 180.0 {
                    return Err("a gate swings -180 to 180 degrees, not 0".into());
                }
                *way = Some(GateWay::Swing(d));
            }
            (Some("seconds"), PuzzleKind::Gate { seconds, .. }) => {
                c.at += 1;
                *seconds = c.float("the seconds it takes")?;
                if !(MOVER_SECONDS.0..=MOVER_SECONDS.1).contains(seconds) {
                    return Err(format!("a gate takes {} to {} seconds", MOVER_SECONDS.0, MOVER_SECONDS.1));
                }
            }
            (Some("open"), PuzzleKind::Gate { open, .. }) => {
                c.at += 1;
                *open = true;
            }
            (Some("by"), PuzzleKind::Gate { by, .. }) => {
                c.at += 1;
                by.push(c.number("the switch's id")?);
                while let Some(Ok(n)) = c.peek_bare().map(str::parse::<u32>) {
                    c.at += 1;
                    by.push(n);
                }
            }
            _ => break,
        }
    }
    if reaction && (model.is_none() || other.is_none()) {
        return Err("a reaction needs its two added models: idle ID react ID".into());
    }
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    let mut place = c.place()?;
    if !sized {
        place.size = kind.size();
    }
    if let PuzzleKind::Block { .. } = kind {
        let [s, h, _] = place.size;
        if !(s > 0.0 && h > 0.0 && s <= BLOCK_MOST && h <= BLOCK_MOST) {
            return Err(format!("a block's size and height are above 0, at most {BLOCK_MOST}"));
        }
        place.size[2] = s;
        place.turn = [0.0; 3];
    }
    c.end()?;
    Ok(Puzzle { place, kind, model, other })
}

/// `[colour R G B] [strength S] [radius R] [off]`, then the place (its size is always 1).
fn read_lamp(c: &mut Cursor) -> Result<Lamp, String> {
    let mut l = Lamp { place: Place::default(), colour: LAMP_COLOUR, strength: LAMP_STRENGTH, radius: LAMP_RADIUS, off: false };
    loop {
        match c.peek_bare() {
            Some("colour" | "color") => {
                c.at += 1;
                for k in 0..3 {
                    l.colour[k] = u8::try_from(c.number::<u32>("the colour")?).map_err(|_| "a colour is three numbers 0 to 255".to_string())?;
                }
            }
            Some("strength") => {
                c.at += 1;
                l.strength = c.float("the strength")?;
                if !(LAMP_STRENGTHS.0..=LAMP_STRENGTHS.1).contains(&l.strength) {
                    return Err(format!("a lamp's strength is {} to {}", LAMP_STRENGTHS.0, LAMP_STRENGTHS.1));
                }
            }
            Some("radius") => {
                c.at += 1;
                l.radius = c.float("the radius")?;
                if !(LAMP_RADII.0..=LAMP_RADII.1).contains(&l.radius) {
                    return Err(format!("a lamp's radius is {} to {}", LAMP_RADII.0, LAMP_RADII.1));
                }
            }
            Some("off") => {
                c.at += 1;
                l.off = true;
            }
            _ => break,
        }
    }
    l.place = c.place()?;
    l.place.size = [1.0; 3];
    c.end()?;
    Ok(l)
}

/// `haze HAZE [fade D] [hero]` (in any order), then the place.
fn read_haze_zone(c: &mut Cursor) -> Result<HazeZone, String> {
    let (mut haze, mut fade, mut hero) = (None, HAZE_FADE, false);
    loop {
        match c.peek_bare() {
            Some("haze") => {
                c.at += 1;
                haze = Some(read_haze(c)?);
            }
            Some("fade") => {
                c.at += 1;
                fade = c.float("the fade")?;
                if !(HAZE_FADES.0..=HAZE_FADES.1).contains(&fade) {
                    return Err(format!("a haze zone's fade is {} to {}", HAZE_FADES.0, HAZE_FADES.1));
                }
            }
            Some("hero") => {
                c.at += 1;
                hero = true;
            }
            _ => break,
        }
    }
    let haze = haze.ok_or("a haze zone needs its haze: haze off, haze PACK or haze R G B STRENGTH [depth D] [tint R G B STRENGTH]")?;
    let place = c.place()?;
    c.end()?;
    Ok(HazeZone { place, haze, fade, hero })
}

/// `drop ITEM [CHANCE]` (again for more), `money N`, `alarm G` and `stays`, in any order, if any.
fn read_fight(c: &mut Cursor) -> Result<Fight, String> {
    let mut f = Fight::default();
    loop {
        match c.peek_bare() {
            Some("drop") => {
                c.at += 1;
                let item: u32 = c.number("the item it drops")?;
                let chance = match c.peek_bare().map(str::parse::<u32>) {
                    Some(Ok(p)) => {
                        c.at += 1;
                        if !(1..=100).contains(&p) {
                            return Err("a drop's chance is 1 to 100 (percent)".into());
                        }
                        p as u8
                    }
                    _ => 100,
                };
                f.drops.push((item, chance));
            }
            Some("money") => {
                c.at += 1;
                f.money = c.number("the NeoPoints it drops")?;
                if f.money > FIGHT_MONEY {
                    return Err(format!("a fall drops at most {FIGHT_MONEY} NeoPoints"));
                }
            }
            Some("alarm") => {
                c.at += 1;
                let g: u32 = c.number("the alarm group")?;
                f.alarm = Some(u8::try_from(g).ok().filter(|g| *g < 0xFF).ok_or("an alarm group is 0 to 254")?);
            }
            Some("stays") => {
                c.at += 1;
                f.stays = true;
            }
            _ => return Ok(f),
        }
    }
}

/// The words `read_fight` reads, each after a space (none for the defaults).
pub fn fight_text(f: &Fight) -> String {
    let mut s = String::new();
    for (item, chance) in &f.drops {
        let _ = write!(s, " drop {item}");
        if *chance != 100 {
            let _ = write!(s, " {chance}");
        }
    }
    if f.money > 0 {
        let _ = write!(s, " money {}", f.money);
    }
    if let Some(g) = f.alarm {
        let _ = write!(s, " alarm {g}");
    }
    if f.stays {
        s.push_str(" stays");
    }
    s
}

/// An item's `price P|never [stock N]` (part 30), if its line has one.
fn read_sale(c: &mut Cursor) -> Result<Option<Sale>, String> {
    match c.peek_bare() {
        Some("price") => c.at += 1,
        Some("stock") => return Err("stock comes after a price: price P stock N".into()),
        _ => return Ok(None),
    }
    let price = if c.peek_bare() == Some("never") {
        c.at += 1;
        SALE_NEVER
    } else {
        let p: i32 = c.number("the price")?;
        if !(i32::from(SALE_PRICES.0)..=i32::from(SALE_PRICES.1)).contains(&p) {
            return Err(format!("a price is {} to {} NeoPoints, or never", SALE_PRICES.0, SALE_PRICES.1));
        }
        p as i16
    };
    let mut stock = None;
    if c.peek_bare() == Some("stock") {
        c.at += 1;
        let n = c.number("how many can be bought")?;
        if !(SALE_STOCK.0..=SALE_STOCK.1).contains(&n) {
            return Err(format!("a stock is {} to {}", SALE_STOCK.0, SALE_STOCK.1));
        }
        stock = Some(n);
    }
    Ok(Some(Sale { price, stock }))
}

/// The words `read_sale` reads, after a space (none when not for sale).
pub fn sale_text(s: &Option<Sale>) -> String {
    let Some(s) = s else { return String::new() };
    let mut t = if s.price == SALE_NEVER { " price never".to_string() } else { format!(" price {}", s.price) };
    if let Some(n) = s.stock {
        let _ = write!(t, " stock {n}");
    }
    t
}

/// `[times F] [keeper ID] [off]`, then the place (its area: 8 by 4 by 8 if no size is given).
fn read_shop(c: &mut Cursor) -> Result<Shop, String> {
    let mut x = Shop { place: Place::default(), times: 1.0, keeper: None, off: false };
    loop {
        match c.peek_bare() {
            Some("times") => {
                c.at += 1;
                x.times = c.float("what the prices are multiplied by")?;
                if !(SHOP_TIMES.0..=SHOP_TIMES.1).contains(&x.times) {
                    return Err(format!("a shop's prices are multiplied by {} to {}", SHOP_TIMES.0, SHOP_TIMES.1));
                }
            }
            Some("keeper") => {
                c.at += 1;
                x.keeper = Some(c.number("the keeper's id")?);
            }
            Some("off") => {
                c.at += 1;
                x.off = true;
            }
            _ => break,
        }
    }
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    x.place = c.place()?;
    if !sized {
        x.place.size = SHOP_SIZE;
    }
    c.end()?;
    Ok(x)
}

/// A hazard's words, as its line writes them before its place.
pub fn hazard_text(x: &Hazard) -> String {
    let mut s = String::new();
    if x.cylinder {
        s.push_str(" cylinder");
    }
    if x.hurt > 0 {
        let _ = write!(s, " hurt {}", x.hurt);
    }
    if x.knock > 0.0 {
        let _ = write!(s, " knock {}", x.knock);
    }
    if let Some((code, seconds)) = x.status {
        let _ = write!(s, " status {}", status_name(code));
        if seconds >= 0 {
            let _ = write!(s, " {seconds}");
        }
    }
    match x.end {
        None => {}
        Some(HazardEnd::Kill(None)) => s.push_str(" kill"),
        Some(HazardEnd::Kill(Some(p))) => {
            let _ = write!(s, " kill {p}");
        }
        Some(HazardEnd::Deadly { surface, to }) => {
            let _ = write!(s, " deadly {}", surface_name(surface));
            if let Some(p) = to {
                let _ = write!(s, " {p}");
            }
        }
        Some(HazardEnd::Drop(p)) => {
            let _ = write!(s, " drop {p}");
        }
    }
    match x.wait {
        None => s.push_str(" once"),
        Some(w) if w != HAZARD_WAIT => {
            let _ = write!(s, " wait {w}");
        }
        Some(_) => {}
    }
    if let Some([on, off, start]) = x.cycle {
        let _ = write!(s, " cycle {on} {off}");
        if start != 0.0 {
            let _ = write!(s, " {start}");
        }
    }
    if let Some([d, t]) = x.swing {
        let _ = write!(s, " swing {d} {t}");
    }
    if let Some(m) = x.model {
        let _ = write!(s, " model {m}");
    }
    if x.off {
        s.push_str(" off");
    }
    s
}

/// Whether the next word is a whole number (an optional point or id).
fn next_whole(c: &Cursor) -> bool {
    c.peek_bare().is_some_and(|w| w.parse::<u32>().is_ok())
}

/// Whether the next word is a number.
fn next_number(c: &Cursor) -> bool {
    c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok())
}

/// A status by name and its optional seconds (-1: the default length).
fn read_status(c: &mut Cursor) -> Result<(u8, i32), String> {
    let name = c.bare("the status")?;
    let code = status_code(&name).ok_or_else(|| format!("a status is {}, not \"{name}\"", STATUS_NAMES.map(|s| s.0).join(", ")))?;
    let seconds = if next_whole(c) { c.number::<i32>("the seconds")? } else { -1 };
    if seconds > STATUS_SECONDS_MOST {
        return Err(format!("a status lasts 0 to {STATUS_SECONDS_MOST} seconds (left out: its own length)"));
    }
    Ok((code, seconds))
}

/// `[cylinder] [hurt N] [knock K] [status NAME [SECONDS]] [kill [POINT] | deadly hot|water|plain [POINT] | drop
/// POINT] [wait S | once] [cycle ON OFF [START]] [swing DEGREES SECONDS] [model ID] [off]`, then the place (its area:
/// 4 by 3 by 4 if no size is given).
fn read_hazard(c: &mut Cursor) -> Result<Hazard, String> {
    let mut x = Hazard { place: Place::default(), cylinder: false, hurt: 0, knock: 0.0, status: None, end: None, wait: Some(HAZARD_WAIT), cycle: None, swing: None, model: None, off: false };
    let one_end = |x: &Hazard| if x.end.is_some() { Err("a hazard has one of kill, deadly and drop".to_string()) } else { Ok(()) };
    loop {
        match c.peek_bare() {
            Some("cylinder") => {
                c.at += 1;
                x.cylinder = true;
            }
            Some("box") => {
                c.at += 1;
                x.cylinder = false;
            }
            Some("hurt") => {
                c.at += 1;
                x.hurt = c.number("the damage")?;
                if x.hurt > HAZARD_HURT_MOST {
                    return Err(format!("a hazard takes 0 to {HAZARD_HURT_MOST} HP a hit"));
                }
            }
            Some("knock") => {
                c.at += 1;
                x.knock = c.float("the push")?;
                if !(HAZARD_KNOCKS.0..=HAZARD_KNOCKS.1).contains(&x.knock) {
                    return Err(format!("a push is {} to {}", HAZARD_KNOCKS.0, HAZARD_KNOCKS.1));
                }
            }
            Some("status") => {
                c.at += 1;
                x.status = Some(read_status(c)?);
            }
            Some("kill") => {
                c.at += 1;
                one_end(&x)?;
                x.end = Some(HazardEnd::Kill(if next_whole(c) { Some(c.number("the point")?) } else { None }));
            }
            Some("deadly") => {
                c.at += 1;
                one_end(&x)?;
                let w = c.bare("hot, water or plain")?;
                let surface = SURFACES.iter().find(|s| s.0 == w).map(|s| s.1).ok_or_else(|| format!("deadly ground is hot, water or plain, not \"{w}\""))?;
                let to = if next_whole(c) { Some(c.number("the point")?) } else { None };
                x.end = Some(HazardEnd::Deadly { surface, to });
            }
            Some("drop") => {
                c.at += 1;
                one_end(&x)?;
                x.end = Some(HazardEnd::Drop(c.number("the point")?));
            }
            Some("wait") => {
                c.at += 1;
                let w = c.float("the seconds")?;
                if !(HAZARD_WAITS.0..=HAZARD_WAITS.1).contains(&w) {
                    return Err(format!("a hazard waits {} to {} seconds between runs", HAZARD_WAITS.0, HAZARD_WAITS.1));
                }
                x.wait = Some(w);
            }
            Some("once") => {
                c.at += 1;
                x.wait = None;
            }
            Some("cycle") => {
                c.at += 1;
                let (on, off) = (c.float("the seconds on")?, c.float("the seconds off")?);
                let start = if next_number(c) { c.float("the start")? } else { 0.0 };
                if !(CYCLE_SECONDS.0..=CYCLE_SECONDS.1).contains(&on) || !(0.0..=CYCLE_SECONDS.1).contains(&off) || !(0.0..=CYCLE_SECONDS.1).contains(&start) {
                    return Err(format!("a cycle is on {} to {} seconds, off and start 0 to {}", CYCLE_SECONDS.0, CYCLE_SECONDS.1, CYCLE_SECONDS.1));
                }
                x.cycle = Some([on, off, start]);
            }
            Some("swing") => {
                c.at += 1;
                let (d, t) = (c.float("the degrees")?, c.float("the seconds")?);
                if !(SWING_DEGREES.0..=SWING_DEGREES.1).contains(&d) || !(SWING_SECONDS.0..=SWING_SECONDS.1).contains(&t) {
                    return Err(format!("a swing is {} to {} degrees each way, over {} to {} seconds", SWING_DEGREES.0, SWING_DEGREES.1, SWING_SECONDS.0, SWING_SECONDS.1));
                }
                x.swing = Some([d, t]);
            }
            Some("model") => {
                c.at += 1;
                x.model = Some(c.number("the model's id")?);
            }
            Some("off") => {
                c.at += 1;
                x.off = true;
            }
            _ => break,
        }
    }
    if matches!(x.end, Some(HazardEnd::Deadly { .. })) && (x.hurt > 0 || x.knock > 0.0 || x.status.is_some()) {
        return Err("a deadly hazard is the game's deadly ground: it only kills (put hurt, knock and status on another hazard)".into());
    }
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    x.place = c.place()?;
    if !sized {
        x.place.size = HAZARD_SIZE;
    }
    c.end()?;
    Ok(x)
}

/// `character REGION ORDINAL [count N] [alive M] [every S] [waves W] [rest S] [off]`, the fight words, then the place
/// (its area: 10 by 4 by 10 if no size is given).
fn read_spawner(c: &mut Cursor) -> Result<Spawner, String> {
    if c.bare("character")? != "character" {
        return Err("a spawner names its character first: character REGION RECORD".into());
    }
    let (region, ordinal) = (c.number("the region")?, c.number("the record")?);
    let mut x = Spawner { region, ordinal, place: Place::default(), count: SPAWN_COUNT, alive: None, every: SPAWN_EVERY, waves: 1, rest: SPAWN_REST, off: false, fight: Fight::default() };
    loop {
        match c.peek_bare() {
            Some("count") => {
                c.at += 1;
                x.count = c.number("how many in a wave")?;
                if !(SPAWN_COUNTS.0..=SPAWN_COUNTS.1).contains(&x.count) {
                    return Err(format!("a wave has {} to {} enemies", SPAWN_COUNTS.0, SPAWN_COUNTS.1));
                }
            }
            Some("alive") => {
                c.at += 1;
                let a = c.number("how many stand at once")?;
                if !(SPAWN_ALIVE.0..=SPAWN_ALIVE.1).contains(&a) {
                    return Err(format!("{} to {} stand at once", SPAWN_ALIVE.0, SPAWN_ALIVE.1));
                }
                x.alive = Some(a);
            }
            Some("every") => {
                c.at += 1;
                x.every = c.float("the seconds between enemies")?;
                if !(SPAWN_EVERIES.0..=SPAWN_EVERIES.1).contains(&x.every) {
                    return Err(format!("enemies come {} to {} seconds apart", SPAWN_EVERIES.0, SPAWN_EVERIES.1));
                }
            }
            Some("waves") => {
                c.at += 1;
                x.waves = c.number("how many waves")?;
                if !(SPAWN_WAVES.0..=SPAWN_WAVES.1).contains(&x.waves) {
                    return Err(format!("a spawner has {} to {} waves", SPAWN_WAVES.0, SPAWN_WAVES.1));
                }
            }
            Some("rest") => {
                c.at += 1;
                x.rest = c.float("the seconds between waves")?;
                if !(SPAWN_RESTS.0..=SPAWN_RESTS.1).contains(&x.rest) {
                    return Err(format!("waves are {} to {} seconds apart", SPAWN_RESTS.0, SPAWN_RESTS.1));
                }
            }
            Some("off") => {
                c.at += 1;
                x.off = true;
            }
            _ => break,
        }
    }
    x.fight = read_fight(c)?;
    let sized = c.words[c.at..].iter().any(|w| matches!(w, Word::Bare(b) if b == "size"));
    x.place = c.place()?;
    if !sized {
        x.place.size = SPAWN_SIZE;
    }
    c.end()?;
    Ok(x)
}

/// `[look PACK] [speed S] [sound CUE radius R [inner R0] [volume V]]`, then the place.
fn read_fall(c: &mut Cursor) -> Result<Fall, String> {
    let mut f = Fall { place: Place::default(), look: None, speed: FALL_SPEED, sound: None };
    loop {
        match c.peek_bare() {
            Some("look") => {
                c.at += 1;
                f.look = Some(c.number("the world")?);
            }
            Some("speed") => {
                c.at += 1;
                f.speed = c.float("the speed")?;
                if !(FALL_SPEEDS.0..=FALL_SPEEDS.1).contains(&f.speed) {
                    return Err(format!("a fall's speed is {} to {} units a second", FALL_SPEEDS.0, FALL_SPEEDS.1));
                }
            }
            Some("sound") => {
                c.at += 1;
                f.sound = Some(read_point_sound(c)?);
            }
            _ => break,
        }
    }
    f.place = c.place()?;
    c.end()?;
    Ok(f)
}

/// A lamp's, haze zone's or fall's settings as its line writes them between its id and its place (what the
/// Inspector shows and takes typed); None for the other pieces.
pub fn look_settings(p: &Piece) -> Option<String> {
    let mut s = String::new();
    match p {
        Piece::Lamp(l) => {
            if l.colour != LAMP_COLOUR {
                let _ = write!(s, " colour {} {} {}", l.colour[0], l.colour[1], l.colour[2]);
            }
            if l.strength != LAMP_STRENGTH {
                let _ = write!(s, " strength {}", l.strength);
            }
            if l.radius != LAMP_RADIUS {
                let _ = write!(s, " radius {}", l.radius);
            }
            if l.off {
                s.push_str(" off");
            }
        }
        Piece::LightZone(z) => {
            s.push(' ');
            s.push_str(&z.settings());
        }
        Piece::HazeZone(z) => {
            let _ = write!(s, " {}", haze_text(&z.haze));
            if z.fade != HAZE_FADE {
                let _ = write!(s, " fade {}", z.fade);
            }
            if z.hero {
                s.push_str(" hero");
            }
        }
        Piece::Spawner(x) => {
            let _ = write!(s, " character {} {}", x.region, x.ordinal);
            if x.count != SPAWN_COUNT {
                let _ = write!(s, " count {}", x.count);
            }
            if let Some(a) = x.alive {
                let _ = write!(s, " alive {a}");
            }
            if x.every != SPAWN_EVERY {
                let _ = write!(s, " every {}", x.every);
            }
            if x.waves != 1 {
                let _ = write!(s, " waves {}", x.waves);
            }
            if x.rest != SPAWN_REST {
                let _ = write!(s, " rest {}", x.rest);
            }
            if x.off {
                s.push_str(" off");
            }
            s.push_str(&fight_text(&x.fight));
        }
        // An added character's: what it drops and keeps when it falls (part 28); an item's: its price (part 30).
        Piece::Added(a) if matches!(a.thing, Thing::Character { .. }) => s.push_str(&fight_text(&a.fight)),
        Piece::Added(a) if matches!(a.thing, Thing::Item { .. }) => s.push_str(&sale_text(&a.sale)),
        Piece::Shop(x) => {
            if x.times != 1.0 {
                let _ = write!(s, " times {}", x.times);
            }
            if let Some(k) = x.keeper {
                let _ = write!(s, " keeper {k}");
            }
            if x.off {
                s.push_str(" off");
            }
        }
        Piece::Fall(f) => {
            if let Some(p) = f.look {
                let _ = write!(s, " look {p}");
            }
            if f.speed != FALL_SPEED {
                let _ = write!(s, " speed {}", f.speed);
            }
            if let Some(snd) = &f.sound {
                let _ = write!(s, " sound {}", point_sound_text(snd));
            }
        }
        Piece::Hazard(x) => s.push_str(&hazard_text(x)),
        Piece::Plants(x) => s.push_str(&x.settings()),
        Piece::Effect(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        Piece::MusicZone(z) => {
            s.push(' ');
            s.push_str(&tune_text(z.tune));
        }
        // Ground paint's look (part 40): a floor look or a disc world's texture, its edge and softness.
        Piece::Paint(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        Piece::Game(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        // A climbing piece's (part 46): ceiling, solid and its model.
        Piece::Climb(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        Piece::Mover(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        // A user's quest (part 49): its name, side, about and rewards; its steps are lines of their own.
        Piece::Quest(q) => {
            s.push(' ');
            s.push_str(&quest_settings(q));
        }
        Piece::Dig(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        // Part 50: a book station's book, a sign's words.
        Piece::Book(x) => {
            let _ = write!(s, " {}", x.book);
        }
        Piece::Sign(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        // A map icon's (part 51): its kind and label.
        Piece::MapIcon(m) => {
            let _ = write!(s, " {} {}", MAP_ICON_WORDS[m.kind.min(2) as usize], quote(&m.label));
        }
        // Part 53: a puzzle piece's.
        Piece::Puzzle(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        // Part 87: a mode's camera, controls and hero.
        Piece::Mode(x) => {
            s.push(' ');
            s.push_str(&x.settings());
        }
        // Part 88: a list's pieces.
        Piece::List(x) => {
            for m in &x.members {
                let _ = write!(s, " {m}");
            }
        }
        _ => return None,
    }
    Some(s.trim_start().to_string())
}

/// The piece with its settings typed as `look_settings` writes them, its place kept.
pub fn with_look_settings(p: &Piece, text: &str) -> Result<Piece, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let mut out = match p {
        Piece::Lamp(_) => Piece::Lamp(read_lamp(&mut c)?),
        Piece::HazeZone(_) => Piece::HazeZone(read_haze_zone(&mut c)?),
        Piece::LightZone(_) => Piece::LightZone(read_light_zone(&mut c)?),
        Piece::Fall(_) => Piece::Fall(read_fall(&mut c)?),
        Piece::Spawner(_) => Piece::Spawner(read_spawner(&mut c)?),
        Piece::Added(a) if matches!(a.thing, Thing::Character { .. }) => {
            let fight = read_fight(&mut c)?;
            c.end()?;
            Piece::Added(Added { fight, ..a.clone() })
        }
        Piece::Added(a) if matches!(a.thing, Thing::Item { .. }) => {
            let sale = read_sale(&mut c)?;
            c.end()?;
            Piece::Added(Added { sale, ..a.clone() })
        }
        Piece::Shop(_) => Piece::Shop(read_shop(&mut c)?),
        Piece::Hazard(_) => Piece::Hazard(read_hazard(&mut c)?),
        Piece::Effect(_) => Piece::Effect(read_effect(&mut c)?),
        Piece::Game(g) => Piece::Game(read_game(&mut c, g.kind.word())?),
        Piece::Dig(_) => Piece::Dig(read_dig(&mut c)?),
        Piece::MusicZone(_) => Piece::MusicZone(read_music_zone(&mut c)?),
        Piece::Climb(x) => Piece::Climb(read_climb(&mut c, x.kind.word())?),
        Piece::Mover(_) => Piece::Mover(read_mover(&mut c)?),
        Piece::Book(_) => Piece::Book(read_book(&mut c)?),
        Piece::Sign(_) => Piece::Sign(read_sign(&mut c)?),
        Piece::MapIcon(_) => {
            let (kind, label) = read_map_icon(&mut c)?;
            c.end()?;
            Piece::MapIcon(MapIcon { place: Place::default(), kind, label })
        }
        Piece::Puzzle(x) => Piece::Puzzle(read_puzzle(&mut c, x.kind.word())?),
        Piece::Mode(_) => Piece::Mode(read_mode(&mut c)?),
        Piece::List(_) => {
            let members = read_members(&mut c)?;
            c.end()?;
            Piece::List(PieceList { place: Place::default(), members })
        }
        Piece::Paint(_) => {
            let p = read_paint(&mut c)?;
            c.end()?;
            Piece::Paint(p)
        }
        Piece::Plants(old) => {
            let p = read_plants(&mut c)?;
            c.end()?;
            Piece::Plants(Plants { spots: old.spots.clone(), ..p })
        }
        Piece::Quest(old) => {
            let q = read_quest(&mut c)?;
            c.end()?;
            Piece::Quest(UserQuest { steps: old.steps.clone(), ..q })
        }
        _ => return Err("this piece has no such settings".into()),
    };
    *out.place_mut() = p.place();
    Ok(out)
}

/// What a chest gives when it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Reward {
    #[default]
    Nothing,
    /// `count` of an item, each dropped as the game drops a chest's item.
    Item { id: u32, count: u32 },
    /// NeoPoints, dropped as coins.
    Money(u32),
}

/// A brand-new level's own settings (absent for an edited disc level).
#[derive(Clone, Debug, PartialEq)]
pub struct NewLevel {
    pub name: String,
    /// The floor's look, an index into `GROUNDS`.
    pub ground: u32,
    /// The sky dome, 1 to `SKIES`; or a disc world's pack (above `SKIES`, docs/EDITOR-ROADMAP.md part 52): that world's
    /// sky as it draws it, its dome (by its area's row, SPEC-0046 Sky domes) and the colour its haze lays over the sky
    /// (`sky_world`).
    pub sky: u32,
    /// The music: a world's music key on the disc (its type-1001 record's), played as in that world; None for the
    /// game's default row.
    pub music: Option<i32>,
    /// The character lights: a disc world's light sets (its pack), taken as that world has them; None for none.
    pub light: Option<u32>,
    /// The haze over the world; None for none.
    pub haze: Option<Haze>,
    /// The disc world whose land this world is built on (`base PACK`, docs/EDITOR-ROADMAP.md part 26): its ground,
    /// scenery, floors and walls, navigation mesh, placed objects, foliage, sky, lights and music, with none of its
    /// level script, characters or doors. None: the flat floor of `ground` and `sky`.
    pub base: Option<u32>,
    /// Part 102: the world on `base` keeps that land's own level script (`base PACK script`): its script runs as in
    /// the game, with its characters, their talk, its doors, events and story flags, and the user's pieces and events
    /// run beside it. `script_off` is what of it the user switched off.
    pub keep_script: bool,
    pub script_off: ScriptOff,
    /// The world's sun and ambient light (docs/EDITOR-ROADMAP.md part 52): they light the characters (slots 1 and 0)
    /// and the ground and the models (`Lighting`); None for the game's own lights and the colours as made.
    pub sun: Option<Sun>,
    pub ambient: Option<[u8; 3]>,
    /// Part 104 (`interior`): the world is an inside (a house's, an inn's). A door of another world into it takes the
    /// hero in as the game's doors take him into its interiors (SPEC-0026 Loading screen and transition fades: Enter
    /// interior), and a door of it out to a world that isn't one brings him back out at the door he came in by
    /// (Leave interior).
    pub interior: bool,
    /// Part 104 (`join WORLD EDGE`): the user's worlds beyond this one's edges, edge to edge, that the hero walks into
    /// as the game's worlds swap when he walks off one onto its neighbour (SPEC-0006 World swap). A flat world only.
    pub joins: BTreeMap<Edge, u32>,
}

impl Default for NewLevel {
    fn default() -> Self {
        NewLevel { name: String::new(), ground: 1, sky: 1, music: None, light: None, haze: None, base: None, keep_script: false, script_off: ScriptOff::default(), sun: None, ambient: None, interior: false, joins: BTreeMap::new() }
    }
}

/// The parts of a land's own level script the user switched off (docs/EDITOR-ROADMAP.md part 102; `script trigger N
/// off` and `script character REGION RECORD off` lines, in a world with `base PACK script`): the script's trigger
/// volumes by their index (its routine doesn't run when the hero walks in, so an event of the user's can take its
/// place) and the land's characters by their region and record (not brought in, so a character of the user's can
/// stand in their place). A placed object is switched off with `object N hide`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptOff {
    pub triggers: BTreeSet<u32>,
    pub characters: BTreeSet<(u32, u32)>,
}

impl ScriptOff {
    pub fn is_empty(&self) -> bool {
        self.triggers.is_empty() && self.characters.is_empty()
    }
}

/// An edge of a user's flat world (part 104's `join`): north is -z, south +z, east +x and west -x, as part 83's sides.
/// Each edge is `USER_FLOOR_HALF` from the world's middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edge {
    North,
    South,
    East,
    West,
}

impl Edge {
    pub const ALL: [Edge; 4] = [Edge::North, Edge::South, Edge::East, Edge::West];

    pub fn word(self) -> &'static str {
        match self {
            Edge::North => "north",
            Edge::South => "south",
            Edge::East => "east",
            Edge::West => "west",
        }
    }

    pub fn from_word(w: &str) -> Option<Edge> {
        Edge::ALL.into_iter().find(|e| e.word() == w)
    }

    /// The edge of the world beyond that meets this one.
    pub fn opposite(self) -> Edge {
        match self {
            Edge::North => Edge::South,
            Edge::South => Edge::North,
            Edge::East => Edge::West,
            Edge::West => Edge::East,
        }
    }

    /// Where the middle of the world joined at this edge is, in this world's frame (x, z): the two floors meet edge to
    /// edge, so it is twice `USER_FLOOR_HALF` away.
    pub fn offset(self) -> [f32; 2] {
        let d = 2.0 * USER_FLOOR_HALF;
        match self {
            Edge::North => [0.0, -d],
            Edge::South => [0.0, d],
            Edge::East => [d, 0.0],
            Edge::West => [-d, 0.0],
        }
    }

    /// The edge a point at (x, z) is past, if any (the farther past when past two, east and west first on a tie).
    pub fn past(x: f32, z: f32) -> Option<Edge> {
        let (ox, oz) = (x.abs() - USER_FLOOR_HALF, z.abs() - USER_FLOOR_HALF);
        if ox <= 0.0 && oz <= 0.0 {
            return None;
        }
        Some(if ox >= oz {
            if x > 0.0 { Edge::East } else { Edge::West }
        } else if z > 0.0 {
            Edge::South
        } else {
            Edge::North
        })
    }
}

/// The words a `join` line takes for its edge.
pub const EDGE_WORDS: [&str; 4] = ["north", "south", "east", "west"];

/// The disc world whose sky a `sky` setting names (one above `SKIES`), else None (a dome by its number).
pub fn sky_world(sky: u32) -> Option<u32> {
    (sky > SKIES).then_some(sky)
}

/// A haze, as the game's atmosphere zone records give one (a depth haze toward a colour and a tint over the whole
/// picture, SPEC-0046 Sky domes and haze.rs): a disc world's own, or this file's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Haze {
    /// Disc world `pack`'s whole-world haze (its first zone with no outline and no gate).
    From(u32),
    /// The depth haze's colour (0 to 255) and strength (0 to 1), its depth (0: the game's default; the disc's
    /// worlds use large numbers, about 1,000,000), and the tint's colour and strength (0: no tint).
    Own { colour: [u8; 3], strength: f32, depth: f32, tint: [u8; 3], tint_strength: f32 },
    /// No haze (an event's `haze off`).
    Off,
}

/// A haze as the file writes it (`haze ...`).
pub fn haze_text(h: &Haze) -> String {
    match h {
        Haze::From(p) => format!("haze {p}"),
        Haze::Off => "haze off".into(),
        Haze::Own { colour: [r, g, b], strength, depth, tint: [tr, tg, tb], tint_strength } => {
            let mut s = format!("haze {r} {g} {b} {strength}");
            if *depth > 0.0 {
                s.push_str(&format!(" depth {depth}"));
            }
            if *tint_strength > 0.0 {
                s.push_str(&format!(" tint {tr} {tg} {tb} {tint_strength}"));
            }
            s
        }
    }
}

/// `off`, a disc world's pack, or `R G B STRENGTH [depth D] [tint R G B STRENGTH]`.
fn read_haze(c: &mut Cursor) -> Result<Haze, String> {
    if c.peek_bare() == Some("off") {
        c.at += 1;
        return Ok(Haze::Off);
    }
    let first: u32 = c.number("a disc world, or a colour (red green blue strength)")?;
    if !c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) {
        return Ok(Haze::From(first));
    }
    let byte = |v: u32| u8::try_from(v).map_err(|_| "a colour is three numbers 0 to 255".to_string());
    let mut colour = [byte(first)?, 0, 0];
    colour[1] = byte(c.number("the green")?)?;
    colour[2] = byte(c.number("the blue")?)?;
    let strength = c.float("the strength (0 to 1)")?;
    let (mut depth, mut tint, mut tint_strength) = (0.0, [0u8; 3], 0.0);
    loop {
        match c.peek_bare() {
            Some("depth") => {
                c.at += 1;
                depth = c.float("the depth")?;
            }
            Some("tint") => {
                c.at += 1;
                for t in tint.iter_mut() {
                    *t = byte(c.number("the tint's colour")?)?;
                }
                tint_strength = c.float("the tint's strength (0 to 1)")?;
            }
            _ => break,
        }
    }
    if !(0.0..=1.0).contains(&strength) || !(0.0..=1.0).contains(&tint_strength) {
        return Err("a haze's strengths are 0 to 1".into());
    }
    if !depth.is_finite() || depth < 0.0 {
        return Err("a haze's depth is 0 (the default) or more".into());
    }
    Ok(Haze::Own { colour, strength, depth, tint, tint_strength })
}

/// A haze written as the file has it after `haze` (`off`, a disc world, or `R G B STRENGTH [depth D] [tint ...]`).
pub fn haze_from_text(t: &str) -> Result<Haze, String> {
    let mut c = Cursor { words: words(t)?, at: 0 };
    let h = read_haze(&mut c)?;
    c.end()?;
    Ok(h)
}

/// A world's sun and ambient as the Inspector shows and takes them typed (part 52): `[sun YAW PITCH [colour R G B]
/// [strength S]] [ambient R G B]`, empty for neither.
pub fn world_light_text(sun: Option<Sun>, ambient: Option<[u8; 3]>) -> String {
    let mut s = String::new();
    if let Some(sun) = sun {
        let _ = write!(s, "sun {}", sun.text());
    }
    if let Some([r, g, b]) = ambient {
        let _ = write!(s, "{}ambient {r} {g} {b}", if s.is_empty() { "" } else { " " });
    }
    s
}

/// The sun and ambient typed as `world_light_text` writes them.
pub fn world_light_from_text(t: &str) -> Result<(Option<Sun>, Option<[u8; 3]>), String> {
    let mut c = Cursor { words: words(t)?, at: 0 };
    let (mut sun, mut ambient) = (None, None);
    loop {
        match c.peek_bare() {
            Some("sun") => {
                c.at += 1;
                sun = Some(read_sun(&mut c)?);
            }
            Some("ambient") => {
                c.at += 1;
                ambient = Some(read_rgb(&mut c, "the ambient light's colour")?);
            }
            _ => break,
        }
    }
    c.end()?;
    Ok((sun, ambient))
}

/// The floors a new level can have (this build's own looks: one tiled floor in these colours).
pub const GROUNDS: [&str; 6] = ["stone", "grass", "sand", "snow", "dirt", "dark"];
/// How many sky domes there are to choose from.
pub const SKIES: u32 = 3;

/// The editor's own words for a piece or a group (docs/EDITOR-ROADMAP.md part 43, as Unity's Hierarchy): the group it
/// is in, and whether the editor's view leaves it out (`hide`) or won't pick or move it there (`lock`). Nothing of
/// them reaches the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Mark {
    pub group: Option<u32>,
    pub hide: bool,
    pub lock: bool,
}

/// A group of the editor's Hierarchy (part 43): a folder of pieces and other groups, named. Its id is shared with the
/// pieces' (`Edits::next_id`); its own `in`, `hide` and `lock` are its mark.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Group {
    pub name: String,
    pub mark: Mark,
}

/// The words a group's or an editor line's mark is written with (after the id, and a group's name).
fn mark_text(m: &Mark) -> String {
    let mut s = String::new();
    if let Some(g) = m.group {
        let _ = write!(s, " in {g}");
    }
    if m.hide {
        s.push_str(" hide");
    }
    if m.lock {
        s.push_str(" lock");
    }
    s
}

/// Reads a mark's words: `in GROUP`, `hide` and `lock`, each at most once, in any order, to the line's end.
fn read_mark(c: &mut Cursor) -> Result<Mark, String> {
    let mut m = Mark::default();
    let mut seen = Vec::new();
    while let Some(w) = c.peek_bare().map(str::to_string) {
        if seen.contains(&w) {
            return Err(format!("\"{w}\" is said twice"));
        }
        match w.as_str() {
            "in" => {
                c.at += 1;
                m.group = Some(c.number("the group it is in")?);
            }
            "hide" => {
                c.at += 1;
                m.hide = true;
            }
            "lock" => {
                c.at += 1;
                m.lock = true;
            }
            _ => break,
        }
        seen.push(w);
    }
    c.end()?;
    Ok(m)
}

/// Everything the editor saved for one level.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Edits {
    pub level: Option<NewLevel>,
    /// Where the hero arrives when the level starts from the editor or a warp with no entry.
    pub start: Option<Place>,
    /// Changes to the disc's placed objects, by object index.
    pub objects: BTreeMap<u32, ObjectEdit>,
    /// Changes to pieces of the level's own scenery mesh.
    pub scenery: BTreeMap<SceneryKey, ObjectEdit>,
    /// The user's pieces, by id (ids are never reused within a file).
    pub pieces: BTreeMap<u32, Piece>,
    /// The names the user gave pieces, by id.
    pub names: BTreeMap<u32, String>,
    /// The names the user gave animations, by whose they are (None the hero, else an added character) and name: the
    /// animation's number (`animname` lines).
    pub anim_names: BTreeMap<(Option<u32>, String), u32>,
    /// A user's world's sculpted ground (`terrain CELL`, docs/EDITOR-ROADMAP.md part 32); its heights are in the land
    /// file beside the level's (`Terrain::to_bytes`), which the app reads and writes.
    pub terrain: Option<Terrain>,
    /// The editor's Hierarchy groups by id (`group` lines, part 43; their ids shared with the pieces'), and its marks on
    /// the pieces (`editor` lines): the group each is in, hidden or locked in its view. The game never reads them.
    pub groups: BTreeMap<u32, Group>,
    pub marks: BTreeMap<u32, Mark>,
}

/// A piece of the level's scenery mesh: its tree (0 the level tree, then the instances, in the
/// order the pack lists them), its leaf's byte offset in that tree, and its number among the
/// leaf's connected pieces (`pieces`). None of these move when the story shows or hides other
/// leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SceneryKey {
    pub tree: u32,
    pub leaf: u32,
    pub piece: u32,
}

/// The connected pieces of a mesh: for each triangle, its piece's number. Triangles are joined
/// when they share a corner position (to 1/1000 of a unit, as a mesh repeats a corner for each of
/// its texture seams). Pieces are numbered by their first triangle, so the numbers depend only on
/// the mesh. Also returns how many pieces there are.
pub fn pieces(positions: &[[f32; 3]], indices: &[u32]) -> (Vec<u32>, u32) {
    let key = |p: [f32; 3]| p.map(|v| (v * 1000.0).round() as i64);
    // Each corner position's first vertex.
    let mut first: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let root_of: Vec<usize> = positions.iter().enumerate().map(|(i, &p)| *first.entry(key(p)).or_insert(i)).collect();
    let mut parent: Vec<usize> = (0..positions.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let tris: Vec<[usize; 3]> = indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]].map(|v| root_of.get(v as usize).copied().unwrap_or(0)))
        .collect();
    if positions.is_empty() {
        return (vec![0; tris.len()], u32::from(!tris.is_empty()));
    }
    for t in &tris {
        let a = find(&mut parent, t[0]);
        for &v in &t[1..] {
            let b = find(&mut parent, v);
            if a != b {
                parent[b] = a;
            }
        }
    }
    let mut number: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    let mut out = Vec::with_capacity(tris.len());
    for t in &tris {
        let r = find(&mut parent, t[0]);
        let next = number.len() as u32;
        out.push(*number.entry(r).or_insert(next));
    }
    let count = number.len() as u32;
    (out, count)
}

/// A line that couldn't be read.
#[derive(Clone, Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub message: String,
}

impl Edits {
    /// Nothing changed and nothing added.
    pub fn is_empty(&self) -> bool {
        self.level.is_none() && self.start.is_none() && self.objects.is_empty() && self.scenery.is_empty() && self.pieces.is_empty() && self.terrain.is_none() && self.groups.is_empty()
    }

    /// The next free id for a new piece (or group: they share the numbers).
    pub fn next_id(&self) -> u32 {
        self.pieces.keys().next_back().max(self.groups.keys().next_back()).map_or(1, |k| k + 1)
    }

    /// Reads a file's text. The lines that can't be read come back as errors; the rest are kept.
    pub fn parse(text: &str) -> (Edits, Vec<LineError>) {
        let mut edits = Edits::default();
        let mut errors = Vec::new();
        let mut header = false;
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !header {
                header = true;
                if trimmed == HEADER {
                    continue;
                }
                errors.push(LineError { line, message: format!("expected \"{HEADER}\" first") });
                if trimmed.starts_with("neo-rs level") {
                    continue;
                }
                // Not a header at all: read it as a normal line.
            }
            if let Err(message) = read_line(&mut edits, trimmed) {
                errors.push(LineError { line, message });
            }
        }
        (edits, errors)
    }

    /// Writes the file's text (the form `parse` reads).
    pub fn write(&self) -> String {
        let mut s = String::new();
        s.push_str(HEADER);
        s.push('\n');
        if let Some(level) = &self.level {
            let _ = writeln!(s, "name {}", quote(&level.name));
            let _ = writeln!(s, "ground {}", GROUNDS.get(level.ground as usize).copied().unwrap_or(GROUNDS[0]));
            let _ = writeln!(s, "sky {}", level.sky);
            if let Some(b) = level.base {
                let _ = writeln!(s, "base {b}{}", if level.keep_script { " script" } else { "" });
            }
            for n in &level.script_off.triggers {
                let _ = writeln!(s, "script trigger {n} off");
            }
            for (r, o) in &level.script_off.characters {
                let _ = writeln!(s, "script character {r} {o} off");
            }
            if level.interior {
                s.push_str("interior\n");
            }
            for (edge, w) in &level.joins {
                let _ = writeln!(s, "join {w} {}", edge.word());
            }
            if let Some(sun) = &level.sun {
                let _ = writeln!(s, "sun {}", sun.text());
            }
            if let Some([r, g, b]) = level.ambient {
                let _ = writeln!(s, "ambient {r} {g} {b}");
            }
            if let Some(m) = level.music {
                let _ = writeln!(s, "music {m}");
            }
            if let Some(p) = level.light {
                let _ = writeln!(s, "light {p}");
            }
            if let Some(h) = &level.haze {
                let _ = writeln!(s, "{}", haze_text(h));
            }
        }
        if let Some(t) = &self.terrain {
            let _ = writeln!(s, "terrain {}", t.cell);
            for (n, l) in &t.layers {
                let _ = writeln!(s, "layer {n} {}", layer_text(l));
            }
        }
        if let Some(start) = &self.start {
            let _ = writeln!(s, "start{}", place_text(start, false));
        }
        for (index, edit) in &self.objects {
            let _ = write!(s, "object {index}");
            if let Some(place) = &edit.place {
                s.push_str(&place_text(place, false));
            }
            if edit.hidden {
                s.push_str(" hide");
            }
            s.push('\n');
        }
        for (k, edit) in &self.scenery {
            let _ = write!(s, "scenery {} {} {}", k.tree, k.leaf, k.piece);
            if let Some(place) = &edit.place {
                s.push_str(&place_text(place, false));
            }
            if edit.hidden {
                s.push_str(" hide");
            }
            s.push('\n');
        }
        // The editor's groups (part 43), each after the group it is in.
        for g in self.groups_in_order() {
            if let Some(x) = self.groups.get(&g) {
                let _ = writeln!(s, "group {g} {}{}", quote(&x.name), mark_text(&x.mark));
            }
        }
        for (id, piece) in &self.pieces {
            match piece {
                Piece::Added(a) => {
                    let _ = write!(s, "add {id} ");
                    match &a.thing {
                        Thing::Model { pack, object } => {
                            let _ = write!(s, "model {pack} {object}");
                        }
                        Thing::Character { region, ordinal } => {
                            let _ = write!(s, "character {region} {ordinal}");
                        }
                        Thing::Item { id } => {
                            let _ = write!(s, "item {id}");
                        }
                        Thing::Scenery { pack, tree, leaf, piece } => {
                            let _ = write!(s, "scenery {pack} {tree} {leaf} {piece}");
                        }
                        Thing::SceneryNear { pack, at, radius, walls } => {
                            let _ = write!(s, "scenery {pack} near {} {} {radius}", at[0], at[1]);
                            if let Some([w, d, yaw]) = walls {
                                let _ = write!(s, " walls {w} {d} {yaw}");
                            }
                        }
                    }
                    s.push_str(&place_text(&a.place, false));
                    if a.solid != Collide::Own {
                        let _ = write!(s, " solid {}", a.solid.word());
                    }
                    if let Some(w) = a.walks {
                        let _ = write!(s, " walks {w}");
                    }
                    if let Some(d) = a.emerge {
                        let _ = write!(s, " emerge {d}");
                    }
                    if a.own {
                        s.push_str(" own");
                        match a.stay {
                            Some(r) if r > 0.0 => {
                                let _ = write!(s, " stay {r}");
                            }
                            Some(_) => s.push_str(" stay"),
                            None => {}
                        }
                    }
                    s.push_str(&fight_text(&a.fight));
                    s.push_str(&sale_text(&a.sale));
                    if a.hidden {
                        s.push_str(" hide");
                    }
                }
                Piece::Path(p) => {
                    let look = PATH_LOOKS.get(p.look as usize).copied().unwrap_or(PATH_LOOKS[0]);
                    let _ = write!(s, "path {id} {look} width {}{}{} points", p.width, if p.closed { " loop" } else { "" }, place_text(&p.place, false));
                    for q in &p.points {
                        let _ = write!(s, " {} {} {}", q[0], q[1], q[2]);
                    }
                }
                Piece::Solid(solid) => {
                    let _ = write!(s, "solid {id} {}{}{}", shape_word(solid.shape), place_text(&solid.place, true), if solid.invisible { " invisible" } else { "" });
                }
                Piece::Event(e) => {
                    let _ = write!(s, "event {id} ");
                    match &e.trigger {
                        Trigger::Area => {
                            let _ = write!(s, "{}{}", shape_word(e.shape), place_text(&e.place, true));
                        }
                        t if t.has_area() => {
                            let _ = write!(s, "{} {}{}", trigger_text(t), shape_word(e.shape), place_text(&e.place, true));
                        }
                        t => {
                            let _ = write!(s, "{}{}", trigger_text(t), place_text(&Place { size: [1.0; 3], ..e.place }, false));
                        }
                    }
                    match e.once {
                        Once::Always => {}
                        Once::Visit => s.push_str(" once"),
                        Once::Ever => s.push_str(" once ever"),
                    }
                    if !e.tests.is_empty() {
                        s.push_str(" if ");
                        let words: Vec<String> = e.tests.iter().map(test_text).collect();
                        s.push_str(&words.join(" and "));
                    }
                    if !e.actions.is_empty() {
                        s.push_str(" do ");
                        let words: Vec<String> = e.actions.iter().map(action_text).collect();
                        s.push_str(&words.join("; "));
                    }
                }
                Piece::Talk(t) => {
                    let _ = write!(s, "talk {id} ");
                    match &t.who {
                        TalkWho::Added(c) => {
                            let _ = write!(s, "{c}");
                        }
                        TalkWho::Town(name) => {
                            let _ = write!(s, "town {}", quote(name));
                        }
                    }
                    s.push_str(&place_text(&Place { size: [1.0; 3], ..t.place }, false));
                    match t.once {
                        Once::Always => {}
                        Once::Visit => s.push_str(" once"),
                        Once::Ever => s.push_str(" once ever"),
                    }
                    if !t.tests.is_empty() {
                        s.push_str(" if ");
                        let words: Vec<String> = t.tests.iter().map(test_text).collect();
                        s.push_str(&words.join(" and "));
                    }
                    for (n, node) in &t.nodes {
                        let _ = write!(s, "\nnode {id} {n} {}", node_text(node));
                    }
                }
                // Part 88: a list's pieces and where the editor shows it.
                Piece::List(l) => {
                    let _ = write!(s, "list {id}");
                    for m in &l.members {
                        let _ = write!(s, " {m}");
                    }
                    s.push_str(&place_text(&Place { size: [1.0; 3], ..l.place }, false));
                }
                Piece::Quest(q) => {
                    let _ = write!(s, "quest {id} {}{}", quest_settings(q), place_text(&Place { size: [1.0; 3], ..q.place }, false));
                    for (n, step) in &q.steps {
                        let _ = write!(s, "\nstep {id} {n} {}", step_text(step));
                    }
                }
                Piece::Point(p) => {
                    let _ = write!(s, "point {id}{}", place_text(&Place { size: [1.0; 3], ..p.place }, false));
                    if let Some(snd) = &p.sound {
                        let _ = write!(s, " sound {}", point_sound_text(snd));
                    }
                }
                Piece::Save(p) => {
                    let _ = write!(s, "savepoint {id}{}", place_text(&Place { size: [1.0; 3], ..p.place }, false));
                }
                Piece::Door(d) => {
                    let to = match d.to {
                        Action::LandDoor { door } => format!("land {door}"),
                        _ => action_text(&d.to),
                    };
                    let _ = write!(s, "door {id} {to}{}{}{}", if d.exit { " exit" } else { "" }, if d.touch { " touch" } else { "" }, place_text(&d.place, true));
                }
                Piece::MapIcon(m) => {
                    let _ = write!(s, "mapicon {id} {} {}{}", MAP_ICON_WORDS[m.kind.min(2) as usize], quote(&m.label), place_text(&Place { size: [1.0; 3], ..m.place }, false));
                }
                Piece::Chest(c) => {
                    let _ = write!(s, "chest {id} {} {}", c.pack, c.group);
                    match c.reward {
                        Reward::Nothing => {}
                        Reward::Item { id, count } => {
                            let _ = write!(s, " item {id} {count}");
                        }
                        Reward::Money(n) => {
                            let _ = write!(s, " money {n}");
                        }
                    }
                    if c.key > 0 {
                        let _ = write!(s, " key {}", c.key);
                    }
                    match c.shot {
                        ChestShot::Own => {}
                        ChestShot::Off => s.push_str(" camera off"),
                        ChestShot::Cameras(a, b) => {
                            let _ = write!(s, " camera {a}{}", b.map_or(String::new(), |b| format!(" {b}")));
                        }
                    }
                    s.push_str(&place_text(&c.place, false));
                }
                Piece::Dig(d) => {
                    let _ = write!(s, "dig {id} {}{}", d.settings(), place_text(&d.place, false));
                }
                Piece::Breakable(b) => {
                    let _ = write!(s, "breakable {id} {} {}", b.pack, b.index);
                    match b.reward {
                        Reward::Nothing => {}
                        Reward::Item { id, count } => {
                            let _ = write!(s, " item {id} {count}");
                        }
                        Reward::Money(n) => {
                            let _ = write!(s, " money {n}");
                        }
                    }
                    if b.once {
                        s.push_str(" once");
                    }
                    if let Some(a) = b.after {
                        let _ = write!(s, " after {a}");
                    }
                    if let Some(k) = b.element {
                        let _ = write!(s, " element {}", element_name(k));
                    }
                    s.push_str(&place_text(&b.place, false));
                }
                Piece::Hill(h) => {
                    let _ = write!(s, "hill {id} {}{}", HILL_SHAPES[(h.shape as usize).min(HILL_SHAPES.len() - 1)], place_text(&h.place, true));
                }
                Piece::Water(w) => {
                    let _ = write!(s, "water {id} {}", if w.deep { "deep" } else { "wade" });
                    if let (true, Some(n)) = (w.deep, w.back) {
                        let _ = write!(s, " back {n}");
                    }
                    if let Some(p) = w.look {
                        let _ = write!(s, " look {p}");
                    }
                    if let Some(f) = w.flow {
                        let _ = write!(s, " flow {}", f.text());
                    }
                    s.push_str(&place_text(&w.place, true));
                }
                Piece::Cut(k) => {
                    let _ = write!(s, "cut {id}");
                    if let Some(n) = k.back {
                        let _ = write!(s, " back {n}");
                    }
                    if k.objects {
                        s.push_str(" objects");
                    }
                    if k.boxes {
                        s.push_str(" boxes");
                    }
                    s.push_str(&place_text(&k.place, true));
                }
                Piece::Boss(b) => {
                    let _ = write!(s, "boss {id} {}", BOSS_FIGHTS.get(b.fight as usize).copied().unwrap_or(BOSS_FIGHTS[0]));
                    if b.near != BOSS_NEAR {
                        let _ = write!(s, " near {}", b.near);
                    }
                    if let Some(n) = b.back {
                        let _ = write!(s, " back {n}");
                    }
                    if b.kit {
                        s.push_str(" kit");
                    }
                    s.push_str(&place_text(&Place { size: [1.0; 3], ..b.place }, false));
                    if b.hidden {
                        s.push_str(" hide");
                    }
                }
                Piece::Camera(k) => {
                    let _ = write!(s, "camera {id}");
                    if k.fov != CAMERA_FOV {
                        let _ = write!(s, " fov {}", k.fov);
                    }
                    s.push_str(&place_text(&k.place, false));
                }
                Piece::Lamp(_) | Piece::HazeZone(_) | Piece::LightZone(_) | Piece::Fall(_) | Piece::Spawner(_) | Piece::Shop(_) | Piece::Hazard(_) | Piece::Effect(_) | Piece::MusicZone(_) | Piece::Game(_) | Piece::Climb(_) | Piece::Mover(_) | Piece::Puzzle(_) | Piece::Book(_) | Piece::Sign(_) | Piece::Mode(_) => {
                    let _ = write!(s, "{} {id}", piece_word(piece));
                    if let Some(t) = look_settings(piece).filter(|t| !t.is_empty()) {
                        let _ = write!(s, " {t}");
                    }
                    let delivery = matches!(piece, Piece::Game(g) if matches!(g.kind, GameKind::Delivery { .. }));
                    let anchor = matches!(piece, Piece::Climb(x) if x.kind == ClimbKind::Anchor);
                    s.push_str(&place_text(&piece.place(), !matches!(piece, Piece::Lamp(_) | Piece::Effect(_) | Piece::Mover(_) | Piece::Sign(_) | Piece::Mode(_)) && !delivery && !anchor));
                }
                Piece::Paint(p) => {
                    let _ = write!(s, "paint {id} {}{}", p.settings(), place_text(&p.place, true));
                }
                Piece::Plants(p) => {
                    let _ = write!(s, "plants {id} {}{}", p.settings(), place_text(&p.place, true));
                    if !p.spots.is_empty() {
                        s.push_str(" spots");
                        for q in &p.spots {
                            let _ = write!(s, " {} {} {} {} {}", q.at[0], q.at[1], q.at[2], q.yaw, q.scale);
                        }
                    }
                }
            }
            s.push('\n');
            if let Some(name) = self.names.get(id).filter(|n| !n.trim().is_empty()) {
                let _ = writeln!(s, "name {id} {}", quote(name));
            }
            if let Some(m) = self.marks.get(id).filter(|m| **m != Mark::default()) {
                let _ = writeln!(s, "editor {id}{}", mark_text(m));
            }
        }
        // A removed character's names go with it.
        for ((who, name), n) in self.anim_names.iter().filter(|((w, _), _)| w.is_none_or(|w| self.pieces.contains_key(&w))) {
            let _ = writeln!(s, "animname {} {name} {n}", who_text(*who));
        }
        s
    }

    /// A piece's name: the user's, if it has one.
    pub fn name(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(String::as_str).filter(|n| !n.trim().is_empty())
    }
}

/// The editor's Hierarchy groups and marks (docs/EDITOR-ROADMAP.md part 43). A group or piece in a group that isn't
/// there, or in a group inside itself, stands at the top.
impl Edits {
    /// The editor's mark on a piece (its `editor` line) or a group (its own words).
    pub fn mark(&self, id: u32) -> Mark {
        match self.groups.get(&id) {
            Some(g) => g.mark,
            None => self.marks.get(&id).copied().unwrap_or_default(),
        }
    }

    /// The group a piece or a group is in: one that is there and doesn't hold it already (None: at the top).
    pub fn in_group(&self, id: u32) -> Option<u32> {
        let g = self.mark(id).group.filter(|g| self.groups.contains_key(g))?;
        let mut at = Some(g);
        for _ in 0..=self.groups.len() {
            match at {
                Some(x) if x == id => return None,
                Some(x) => at = self.mark(x).group.filter(|g| self.groups.contains_key(g)),
                None => return Some(g),
            }
        }
        // A ring of groups none of which is `id`: it hangs from the ring's first.
        Some(g)
    }

    /// The groups a piece or a group is in, the nearest first.
    pub fn ancestors(&self, id: u32) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        let mut at = self.in_group(id);
        while let Some(g) = at.filter(|g| !out.contains(g) && *g != id) {
            out.push(g);
            at = self.in_group(g);
        }
        out
    }

    /// Whether the editor's view leaves a piece or a group out: its own `hide`, or a group's it is in.
    pub fn hidden_in_view(&self, id: u32) -> bool {
        self.mark(id).hide || self.ancestors(id).iter().any(|g| self.mark(*g).hide)
    }

    /// Whether the editor's Scene view won't pick or move a piece or a group: its own `lock`, or a group's it is in.
    pub fn locked_in_view(&self, id: u32) -> bool {
        self.mark(id).lock || self.ancestors(id).iter().any(|g| self.mark(*g).lock)
    }

    /// The groups in the order the file has them: each after the group it is in, the ids in order among their
    /// neighbours.
    pub fn groups_in_order(&self) -> Vec<u32> {
        let mut out = Vec::new();
        let mut todo: Vec<u32> = self.groups.keys().copied().filter(|g| self.in_group(*g).is_none()).rev().collect();
        while let Some(g) = todo.pop() {
            if out.contains(&g) {
                continue;
            }
            out.push(g);
            todo.extend(self.groups.keys().copied().filter(|x| self.in_group(*x) == Some(g)).rev());
        }
        out
    }

    /// The pieces in group `g` and in the groups inside it, in order.
    pub fn group_pieces(&self, g: u32) -> Vec<u32> {
        self.pieces.keys().copied().filter(|id| self.ancestors(*id).contains(&g)).collect()
    }

    /// The groups inside group `g`, at any depth.
    pub fn groups_inside(&self, g: u32) -> Vec<u32> {
        self.groups.keys().copied().filter(|x| *x != g && self.ancestors(*x).contains(&g)).collect()
    }

    /// Puts a piece or a group in group `to` (None: at the top). False (and nothing changed) when there's no such
    /// piece or group, `to` isn't a group, or it would put a group inside itself.
    pub fn set_group(&mut self, id: u32, to: Option<u32>) -> bool {
        if to.is_some_and(|g| !self.groups.contains_key(&g) || g == id || (self.groups.contains_key(&id) && self.ancestors(g).contains(&id))) {
            return false;
        }
        if let Some(x) = self.groups.get_mut(&id) {
            x.mark.group = to;
            return true;
        }
        if !self.pieces.contains_key(&id) {
            return false;
        }
        let m = self.marks.entry(id).or_default();
        m.group = to;
        if *m == Mark::default() {
            self.marks.remove(&id);
        }
        true
    }

    /// Sets a piece's or a group's own `hide` (`lock` with `lock`). False when there's no such piece or group.
    pub fn set_view(&mut self, id: u32, lock: bool, on: bool) -> bool {
        let m = match self.groups.get_mut(&id) {
            Some(x) => &mut x.mark,
            None if self.pieces.contains_key(&id) => self.marks.entry(id).or_default(),
            None => return false,
        };
        if lock {
            m.lock = on;
        } else {
            m.hide = on;
        }
        self.marks.retain(|_, m| *m != Mark::default());
        true
    }

    /// Group `g` taken away, what is in it put in the group it was in (as Unity's unparenting keeps the children).
    pub fn ungroup(&mut self, g: u32) -> bool {
        let up = self.in_group(g);
        let Some(_) = self.groups.remove(&g) else { return false };
        for x in self.groups.values_mut().filter(|x| x.mark.group == Some(g)) {
            x.mark.group = up;
        }
        for m in self.marks.values_mut().filter(|m| m.group == Some(g)) {
            m.group = up;
        }
        self.marks.retain(|_, m| *m != Mark::default());
        true
    }

    /// The marks of pieces that are gone (a removed piece's id may be given again) and those that say nothing let go.
    pub fn tidy_marks(&mut self) {
        let pieces = &self.pieces;
        self.marks.retain(|id, m| pieces.contains_key(id) && *m != Mark::default());
    }
}

fn shape_word(shape: Shape) -> &'static str {
    match shape {
        Shape::Box => "box",
        Shape::Ramp => "ramp",
        Shape::Cylinder => "cylinder",
        Shape::Steps => "steps",
    }
}

/// A trigger as the file writes it.
pub fn trigger_text(t: &Trigger) -> String {
    match t {
        Trigger::Area => "area".into(),
        Trigger::Talk(id) => format!("talk {id}"),
        Trigger::Town(name) => format!("talk town {}", quote(name)),
        Trigger::Locked(id) => format!("locked {id}"),
        Trigger::Pickup(id) => format!("pickup {id}"),
        Trigger::Defeat(id) => format!("defeat {id}"),
        Trigger::Enter => "enter".into(),
        Trigger::When => "when".into(),
        Trigger::Timer(name) => format!("timer {name}"),
        Trigger::Broken(id) => format!("broken {id}"),
        Trigger::Cleared { id, wave: None } => format!("cleared {id}"),
        Trigger::Cleared { id, wave: Some(w) } => format!("cleared {id} {w}"),
        Trigger::Bought(None) => "bought".to_string(),
        Trigger::Bought(Some(id)) => format!("bought {id}"),
        Trigger::Died { spare: false } => "died".into(),
        Trigger::Died { spare: true } => "died spare".into(),
        Trigger::Leave => "leave".into(),
        Trigger::Enters(id) => format!("enters {id}"),
        Trigger::Hit => "hit".into(),
        Trigger::Won(id) => format!("won {id}"),
        Trigger::Lost(id) => format!("lost {id}"),
        Trigger::Used { item, instead } => format!("used{}{}", item.map_or(String::new(), |t| format!(" {t}")), if *instead { " instead" } else { "" }),
        Trigger::Dug(id) => format!("dug {id}"),
        Trigger::Press(words) => format!("press {}", quote(words)),
        Trigger::Switched { id, on } => format!("switched {id}{}", match on {
            None => "",
            Some(true) => " on",
            Some(false) => " off",
        }),
        Trigger::Petpet(k) => format!("petpet{}", k.map_or(String::new(), |k| format!(" {k}"))),
        Trigger::Button { button, hold_ms, mode } => format!(
            "button {}{}{}",
            button_word(*button),
            hold_ms.map_or(String::new(), |ms| format!(" hold {}", ms as f32 / 1000.0)),
            mode.map_or(String::new(), |m| format!(" mode {m}"))
        ),
        Trigger::Out(name) => format!("out {name}"),
        Trigger::Gone(t) => format!("gone {t}"),
        Trigger::Touch { a, b, within_cm } => format!("touch {} {}{}", a.word(), b.word(), within_cm.map_or(String::new(), |cm| format!(" within {}", cm as f32 / 100.0))),
        Trigger::HitPiece { id, times } => if *times == 1 { format!("hit {id}") } else { format!("hit {id} times {times}") },
    }
}

/// A test as the file writes it.
pub fn test_text(t: &Test) -> String {
    match t {
        Test::Flag { flag, on } => format!("flag {flag} {}", if *on { "on" } else { "off" }),
        Test::Value { name, op, n } => format!("value {name} {} {n}", op.word()),
        Test::Item { id, op, n } => format!("item {id} {} {n}", op.word()),
        Test::Money { op, n } => format!("money {} {n}", op.word()),
        Test::Quest { name, is } => format!("quest {} {}", quote(name), is.word()),
        Test::Step { name, op, n } => format!("step {} {} {n}", quote(name), op.word()),
        Test::Alive { id, op, n } => format!("alive {id} {} {n}", op.word()),
        Test::Hp { id, op, n } => format!("hp {id} {} {n}", op.word()),
        Test::HeroHp { op, n } => format!("hp hero {} {n}", op.word()),
        Test::Near { id, r } => format!("near {id} {r}"),
        Test::Hero(h) => format!("hero {}", if *h == 1 { "roberta" } else { "tor" }),
        Test::Chance(n) => format!("chance {n}"),
        Test::Time { op, s } => format!("time {} {s}", op.word()),
        Test::Movie { n, seen } => format!("movie {n} {}", if *seen { "seen" } else { "unseen" }),
        Test::Clock { op, s } => format!("clock {} {s}", op.word()),
        Test::Score { id, op, n } => format!("score {id} {} {n}", op.word()),
        Test::Mote { word, element } => format!("mote {} {}", MOTE_WORDS[(*word as usize).min(2)], if *element == 0 { "none" } else { element_name(*element) }),
        Test::Dig { id, is } => format!("dig {id} {}", is.word()),
        Test::Switch { id, on } => format!("switch {id} {}", if *on { "on" } else { "off" }),
        Test::Gate { id, open } => format!("gate {id} {}", if *open { "open" } else { "shut" }),
        Test::Facing { id, degrees } => format!("facing {id} {degrees}"),
        Test::Petpet(k) => format!("petpet {}", pet_word(*k)),
        Test::Players { op, n } => format!("players {} {n}", op.word()),
        Test::Best { name, than: Some((op, n)) } => format!("best {name} {} {n}", op.word()),
        Test::Best { name, than: None } => format!("best {name} beaten"),
        Test::Spawned { id, op, n } => format!("spawned {} {} {n}", id.map_or("all".to_string(), |t| t.to_string()), op.word()),
        Test::Hits { id, op, n } => format!("hits {id} {} {n}", op.word()),
    }
}

/// An `animate` action's words after its id (part 45): `play` or `loop` with a speed other than 1, `time` with its
/// seconds, `stop`, `first` or `last`.
pub fn anim_do_text(how: &AnimDo) -> String {
    match how {
        AnimDo::Play(s) if *s == 1.0 => "play".into(),
        AnimDo::Play(s) => format!("play {s}"),
        AnimDo::Loop(s) if *s == 1.0 => "loop".into(),
        AnimDo::Loop(s) => format!("loop {s}"),
        AnimDo::Time(t) => format!("time {t}"),
        AnimDo::Stop => "stop".into(),
        AnimDo::First => "first".into(),
        AnimDo::Last => "last".into(),
    }
}

/// An action as the file writes it.
/// A character's id, or `hero` for None.
fn who_text(who: Option<u32>) -> String {
    who.map_or("hero".into(), |id| id.to_string())
}

pub fn action_text(a: &Action) -> String {
    match a {
        Action::Warp { pack, entry } => format!("warp {pack} {entry}"),
        Action::Go { pack, point } => format!("go {pack} {point}"),
        Action::Exit { pack, point } => format!("exit {pack} {point}"),
        Action::Credits => "credits".into(),
        Action::LandDoor { door } => format!("landdoor {door}"),
        Action::Home { who, wait } => format!("home {who}{}", if *wait { " wait" } else { "" }),
        Action::Text(t) => format!("text {}", quote(t)),
        Action::Say { who, text } => format!("say {} {}", quote(who), quote(text)),
        Action::Show(id) => format!("show {id}"),
        Action::Hide(id) => format!("hide {id}"),
        Action::Flag { flag, on } => format!("flag {flag} {}", if *on { "on" } else { "off" }),
        Action::Set { name, n } => format!("set {name} {n}"),
        Action::Add { name, n } => format!("add {name} {n}"),
        Action::Give { item, n } => format!("give {item} {n}"),
        Action::Take { item, n } => format!("take {item} {n}"),
        Action::Money(n) => format!("money {n}"),
        Action::Heal => "heal".into(),
        Action::HealBy(n) => format!("heal {n}"),
        Action::Hurt { n, knock, from } => format!("hurt {n}{}{}", if *knock > 0.0 { format!(" knock {knock}") } else { String::new() }, from.map_or(String::new(), |f| format!(" from {f}"))),
        Action::Status { code, seconds } => format!("status {}{}", status_name(*code), if *seconds >= 0 { format!(" {seconds}") } else { String::new() }),
        Action::Switch { hero, effects, fade } => format!("switch {}{}{}", SWAP_WORDS[(*hero as usize).min(1)], if *effects { " effects" } else { "" }, if *fade { " fade" } else { "" }),
        Action::Swap(m) => format!("swap {}", SWAP_WORDS.get(*m as usize).copied().unwrap_or("free")),
        Action::Equip { mote, word, hero } => format!(
            "equip {} {}{}",
            mote.map_or("none".to_string(), |m| m.to_string()),
            MOTE_WORDS[(*word as usize).min(2)],
            hero.map_or(String::new(), |h| format!(" {}", SWAP_WORDS[(h as usize).min(1)]))
        ),
        Action::Charge { mote, word, n } => format!("charge {} {n}", mote.map_or(MOTE_WORDS[(*word as usize).min(2)].to_string(), |m| m.to_string())),
        Action::Kill => "kill".into(),
        Action::Control(on) => format!("control {}", if *on { "on" } else { "off" }),
        Action::Checkpoint(p) => format!("checkpoint {p}"),
        Action::Drop(p) => format!("drop {p}"),
        Action::Hazard { id, on: true } => format!("hazard {id}"),
        Action::Hazard { id, on: false } => format!("hazard {id} off"),
        Action::Effect { id, on } => format!("effect {id} {}", if *on { "start" } else { "stop" }),
        Action::Clock(ClockDo::Up(None)) => "clock up".into(),
        Action::Clock(ClockDo::Up(Some(s))) => format!("clock up {s}"),
        Action::Clock(ClockDo::Down(s)) => format!("clock down {s}"),
        Action::Clock(ClockDo::Stop) => "clock stop".into(),
        Action::Clock(ClockDo::Go) => "clock go".into(),
        Action::Clock(ClockDo::Off) => "clock off".into(),
        Action::Clock(ClockDo::Colour([r, g, b])) => format!("clock colour {r} {g} {b}"),
        Action::Game { id, on } => format!("game {id} {}", if *on { "start" } else { "stop" }),
        Action::Bar { id: None, .. } => "bar off".into(),
        Action::Bar { id: Some(id), name } => format!("bar {id}{}", name.as_ref().map_or(String::new(), |n| format!(" {}", quote(n)))),
        Action::Message { text: None, .. } => "message off".into(),
        Action::Message { text: Some(t), seconds } => format!("message {}{}", quote(t), if *seconds != MESSAGE_SECONDS { format!(" {seconds}") } else { String::new() }),
        Action::Prompt { button, text, seconds } => {
            let b = PROMPT_BUTTONS.get(*button as usize).copied().unwrap_or("square");
            match text {
                None => format!("prompt {b} off"),
                Some(t) => format!("prompt {b} {}{}", quote(t), seconds.map_or(String::new(), |s| format!(" {s}"))),
            }
        }
        Action::Animate { id, object, how, wait } => format!("animate {}{id} {}{}", if *object { "object " } else { "" }, anim_do_text(how), if *wait { " wait" } else { "" }),
        Action::Mover { id, go, wait } => format!(
            "mover {id} {}{}",
            match go {
                MoverDo::Start => "start",
                MoverDo::Stop => "stop",
                MoverDo::Back => "back",
            },
            if *wait { " wait" } else { "" }
        ),
        Action::Map { world: None, dig } => format!("map {dig}"),
        Action::Map { world: Some(w), dig } => format!("map {w} {dig}"),
        Action::Block { id, go } => match go {
            BlockDo::Home => format!("block {id} home"),
            BlockDo::To(p) => format!("block {id} to {p}"),
            BlockDo::Off => format!("block {id} off"),
            BlockDo::On => format!("block {id} on"),
        },
        Action::Gate { id, go, wait } => format!(
            "gate {id} {}{}",
            match go {
                GateDo::Open => "open",
                GateDo::Shut => "shut",
                GateDo::Toggle => "toggle",
            },
            if *wait { " wait" } else { "" }
        ),
        Action::Flip { id, on } => format!("flip {id} {}", match on {
            Some(true) => "on",
            Some(false) => "off",
            None => "toggle",
        }),
        Action::Turn { id, to, degrees, wait } => format!(
            "turn {id}{}{}",
            match (to, degrees) {
                (true, Some(d)) => format!(" to {d}"),
                (false, Some(d)) => format!(" by {d}"),
                _ => String::new(),
            },
            if *wait { " wait" } else { "" }
        ),
        Action::React { id, wait } => format!("react {id}{}", if *wait { " wait" } else { "" }),
        Action::If(tests) => format!("if {}", tests.iter().map(test_text).collect::<Vec<_>>().join(" and ")),
        Action::Else => "else".into(),
        Action::End => "end".into(),
        Action::Repeat(n) => format!("repeat {n}"),
        Action::Meanwhile => "meanwhile".into(),
        Action::Save => "save".into(),
        Action::Quest { name, text } => format!("quest {} {}", quote(name), quote(text)),
        Action::Done(name) => format!("done {}", quote(name)),
        Action::Step { name, to: Some(n) } => format!("step {} {n}", quote(name)),
        Action::Step { name, to: None } => format!("step {} next", quote(name)),
        Action::Wait(t) => format!("wait {t}"),
        Action::Line { pack, n } => format!("line {pack} {n}"),
        Action::Camera { id, look, at } => format!("camera {id}{}", look_text(*look, *at)),
        Action::Glide { id, seconds } => format!("glide {id} {seconds}"),
        Action::CameraOff => "camera off".into(),
        Action::Movie(n) => format!("movie {n}"),
        Action::Walk { who, point, wait } => format!("walk {} {point}{}", who_text(*who), if *wait { " wait" } else { "" }),
        Action::Place { id, point } => format!("place {id} {point}"),
        Action::Face { who, at } => format!("face {} {}", who_text(*who), who_text(*at)),
        Action::Sound { cue, at, bank } => format!("sound {cue}{}{}", at.map_or(String::new(), |p| format!(" {p}")), bank_text(*bank)),
        Action::Loop { cue, at, bank, on } => format!("sound {cue}{}{} {}", at.map_or(String::new(), |p| format!(" {p}")), bank_text(*bank), if *on { "loop" } else { "stop" }),
        Action::Music(t) => format!("music {}", t.map_or("back".to_string(), tune_text)),
        Action::Sting(n) => format!("sting {n}"),
        Action::Haze(h) => haze_text(h),
        Action::Move { id, point, seconds, wait } => format!("move {id} {point} {seconds}{}", if *wait { " wait" } else { "" }),
        Action::Timer { name, seconds, repeat } => match seconds {
            Some(s) => format!("timer {name} {s}{}", if *repeat { " repeat" } else { "" }),
            None => format!("timer {name} off"),
        },
        Action::Counter { name, label, of, shown } => match label {
            Some(l) => format!(
                "counter {name} {}{}{}",
                quote(l),
                of.map_or(String::new(), |n| format!(" of {n}")),
                if *shown == Shown::List { String::new() } else { format!(" {}", shown.word()) }
            ),
            None => format!("counter {name} off"),
        },
        Action::Anim { who, anim, looped, wait } => format!(
            "anim {} {}{}{}",
            who.map_or("hero".to_string(), |w| w.to_string()),
            anim.word(),
            if *looped { " loop" } else { "" },
            if *wait { " wait" } else { "" }
        ),
        Action::Ride { path, seconds, up, look, at } => format!("ride {path} {seconds}{}{}", if *up != RIDE_UP { format!(" up {up}") } else { String::new() }, look_text(*look, *at)),
        Action::Fight(id) => format!("fight {id}"),
        Action::Break(id) => format!("break {id}"),
        Action::Spawn { id, on: true } => format!("spawn {id}"),
        Action::Spawn { id, on: false } => format!("spawn {id} off"),
        // Part 89: a copy (all its words left out, it is written as a bare spawn, which copies the same way).
        Action::SpawnCopy(x) => format!("spawn {}{}", x.id, spawn_copy_words(x)),
        Action::Despawn(Some(t)) => format!("despawn {t}"),
        Action::Despawn(None) => "despawn all".into(),
        Action::Shop { id, on: true } => format!("shop {id}"),
        Action::Shop { id, on: false } => format!("shop {id} off"),
        Action::Fade { out, seconds, colour, wait } => format!(
            "fade {} {seconds}{}{}",
            if *out { "out" } else { "in" },
            match colour {
                [0, 0, 0] => String::new(),
                [255, 255, 255] => " white".to_string(),
                [r, g, b] => format!(" rgb {r} {g} {b}"),
            },
            if *wait { " wait" } else { "" }
        ),
        Action::Letterbox { on, seconds, wait } => format!("letterbox {} {seconds}{}", if *on { "on" } else { "off" }, if *wait { " wait" } else { "" }),
        Action::Shake { seconds, strength } => format!("shake {seconds}{}", if *strength != 1.0 { format!(" {strength}") } else { String::new() }),
        Action::Mode { id, on } => format!("mode {id} {}", if *on { "on" } else { "off" }),
        Action::Random { name, lo, hi } => format!("random {name} {lo} {hi}"),
        Action::Choose => "choose".into(),
        Action::Or => "or".into(),
        // Never in a level; shown as a comment where a queue is listed.
        Action::Player(k) => format!("# player {}", *k as u32 + 1),
        Action::Pick(id) => format!("pick {id}"),
        Action::Best(name) => format!("best {name}"),
        Action::Finish { id, won } => format!("mode {id} {}", if *won { "win" } else { "lose" }),
        Action::Track { keys, look, at } => {
            let mut s = String::from("track");
            for (k, (seconds, camera)) in keys.iter().enumerate() {
                if k > 0 {
                    let _ = write!(s, " {seconds}");
                }
                let _ = write!(s, " {camera}");
            }
            s + &look_text(*look, *at)
        }
    }
}

/// A camera's `look` words: none, ` look` (the hero) or ` look ID` (an added thing).
fn look_text(look: bool, at: Option<u32>) -> String {
    match (look, at) {
        (false, _) => String::new(),
        (true, None) => " look".into(),
        (true, Some(t)) => format!(" look {t}"),
    }
}

/// A `look` and what at, read after a camera's words: none, `look` (the hero) or `look ID`.
fn read_look(c: &mut Cursor) -> Result<(bool, Option<u32>), String> {
    if c.peek_bare() != Some("look") {
        return Ok((false, None));
    }
    c.at += 1;
    if c.peek_bare().is_some_and(|w| w.parse::<u32>().is_ok()) {
        return Ok((true, Some(c.number("what to look at")?)));
    }
    Ok((true, None))
}

/// An action read from its words (as on an event's line after `do`), with nothing after it.
pub fn action_from_text(text: &str) -> Result<Action, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let a = read_action(&mut c)?;
    c.end()?;
    Ok(a)
}

/// Whether a word can name a quest value: a letter or `_` first, then letters, digits and `_`.
pub fn value_name_ok(w: &str) -> bool {
    let mut c = w.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|k| k.is_ascii_alphanumeric() || k == '_')
}

/// Whether a word can name an animation (an `animname` line): as a value's name, and not one of the `anim`
/// action's own words.
pub fn anim_name_ok(w: &str) -> bool {
    value_name_ok(w) && !matches!(w, "stop" | "loop" | "wait" | "hero")
}

/// The names a text shows the game's own numbers by (part 35), not quest values: `{money}` the hero's Neopoints,
/// `{hp}` and `{maxhp}` his health and most health, `{time}` the seconds since he came into the world, `{clock}` the
/// whole seconds on the HUD clock (part 39), `{players}` how many play (part 57).
pub const TEXT_NAMES: &[&str] = &["money", "hp", "maxhp", "time", "clock", "players"];

/// A text with each `{name}` put in as the quest value's number (`value`); a `{` with no name and `}` after it
/// is kept as it is.
pub fn fill(text: &str, value: impl Fn(&str) -> i32) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('}') {
            Some(j) if value_name_ok(&after[..j]) => {
                let _ = write!(out, "{}", value(&after[..j]));
                rest = &after[j + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// ` at x y z turn a b c size x y z`, leaving out the parts at their defaults (`size` is always
/// written for solids and areas, whose size is their extent).
fn place_text(p: &Place, always_size: bool) -> String {
    let mut s = String::new();
    if p.at != [0.0; 3] {
        let _ = write!(s, " at {} {} {}", p.at[0], p.at[1], p.at[2]);
    }
    if p.turn != [0.0; 3] {
        let _ = write!(s, " turn {} {} {}", p.turn[0], p.turn[1], p.turn[2]);
    }
    if always_size || p.size != [1.0; 3] {
        let _ = write!(s, " size {} {} {}", p.size[0], p.size[1], p.size[2]);
    }
    s
}

/// A string in double quotes, with `\` and `"` escaped and line breaks as `\n`.
pub(crate) fn quote(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => {}
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// A word of a line: a bare word, a quoted string, or the `;` between actions.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Word {
    Bare(String),
    Quoted(String),
    Semi,
}

pub(crate) fn words(line: &str) -> Result<Vec<Word>, String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == ';' {
            chars.next();
            out.push(Word::Semi);
        } else if c == '"' {
            chars.next();
            let mut s = String::new();
            let mut closed = false;
            while let Some(c) = chars.next() {
                match c {
                    '"' => {
                        closed = true;
                        break;
                    }
                    '\\' => match chars.next() {
                        Some('n') => s.push('\n'),
                        Some(c) => s.push(c),
                        None => return Err("a quote ends with \\".into()),
                    },
                    c => s.push(c),
                }
            }
            if !closed {
                return Err("a quote isn't closed".into());
            }
            out.push(Word::Quoted(s));
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() || c == ';' || c == '"' {
                    break;
                }
                s.push(c);
                chars.next();
            }
            out.push(Word::Bare(s));
        }
    }
    Ok(out)
}

/// Reads words one at a time.
struct Cursor {
    words: Vec<Word>,
    at: usize,
}

impl Cursor {
    fn peek(&self) -> Option<&Word> {
        self.words.get(self.at)
    }
    fn peek_bare(&self) -> Option<&str> {
        match self.peek() {
            Some(Word::Bare(s)) => Some(s),
            _ => None,
        }
    }
    fn bare(&mut self, what: &str) -> Result<String, String> {
        match self.words.get(self.at) {
            Some(Word::Bare(s)) => {
                self.at += 1;
                Ok(s.clone())
            }
            _ => Err(format!("expected {what}")),
        }
    }
    fn number<T: std::str::FromStr>(&mut self, what: &str) -> Result<T, String> {
        let w = self.bare(what)?;
        w.parse().map_err(|_| format!("{what} should be a number, not \"{w}\""))
    }
    fn float(&mut self, what: &str) -> Result<f32, String> {
        let v: f32 = self.number(what)?;
        if v.is_finite() { Ok(v) } else { Err(format!("{what} isn't a usable number")) }
    }
    fn three(&mut self, what: &str) -> Result<[f32; 3], String> {
        Ok([self.float(what)?, self.float(what)?, self.float(what)?])
    }
    fn quoted(&mut self, what: &str) -> Result<String, String> {
        match self.words.get(self.at) {
            Some(Word::Quoted(s)) => {
                self.at += 1;
                Ok(s.clone())
            }
            _ => Err(format!("expected {what} in double quotes")),
        }
    }
    fn on_off(&mut self) -> Result<bool, String> {
        match self.bare("on or off")?.as_str() {
            "on" => Ok(true),
            "off" => Ok(false),
            w => Err(format!("expected on or off, not \"{w}\"")),
        }
    }
    fn done(&self) -> bool {
        self.at >= self.words.len()
    }
    /// The word `w` next, or what was found instead.
    fn expect(&mut self, w: &str) -> Result<(), String> {
        match self.bare(w)? {
            x if x == w => Ok(()),
            x => Err(format!("expected {w}, not \"{x}\"")),
        }
    }
    /// Reads the `at`, `turn` and `size` parts that follow, if any.
    fn place(&mut self) -> Result<Place, String> {
        let mut p = Place::default();
        loop {
            match self.peek_bare() {
                Some("at") => {
                    self.at += 1;
                    p.at = self.three("a position")?;
                }
                Some("turn") => {
                    self.at += 1;
                    p.turn = self.three("a turn")?;
                }
                Some("size") => {
                    self.at += 1;
                    p.size = self.three("a size")?;
                    if p.size.iter().any(|v| *v <= 0.0) {
                        return Err("a size must be above 0".into());
                    }
                }
                _ => return Ok(p),
            }
        }
    }
    fn shape(&mut self) -> Result<Shape, String> {
        match self.bare("a shape")?.as_str() {
            "box" => Ok(Shape::Box),
            "ramp" => Ok(Shape::Ramp),
            "cylinder" => Ok(Shape::Cylinder),
            w => Err(format!("\"{w}\" isn't a shape (box, ramp or cylinder)")),
        }
    }
    fn end(&self) -> Result<(), String> {
        match self.peek() {
            None => Ok(()),
            Some(Word::Bare(s)) | Some(Word::Quoted(s)) => Err(format!("didn't expect \"{s}\"")),
            Some(Word::Semi) => Err("didn't expect \";\"".into()),
        }
    }
}

pub(crate) fn read_line(edits: &mut Edits, line: &str) -> Result<(), String> {
    let mut c = Cursor { words: words(line)?, at: 0 };
    let keyword = c.bare("a keyword")?;
    if !has_form(LINE_FORMS, &keyword) {
        return Err(format!("unknown line \"{keyword}\""));
    }
    match keyword.as_str() {
        "name" => {
            // `name ID "..."` names a piece (after its line); `name "..."` the level.
            if c.peek_bare().is_some() {
                let id: u32 = c.number("the id")?;
                let name = c.quoted("the name")?;
                c.end()?;
                if !edits.pieces.contains_key(&id) {
                    return Err(format!("there is no piece {id} before this name"));
                }
                edits.names.insert(id, name);
                return Ok(());
            }
            let name = c.quoted("the name")?;
            c.end()?;
            edits.level.get_or_insert_with(NewLevel::default).name = name;
        }
        "group" => {
            // `group ID "NAME" [in GROUP] [hide] [lock]`: a folder of the editor's Hierarchy (part 43).
            let id: u32 = c.number("the group's id")?;
            if id == 0 {
                return Err("ids start at 1".into());
            }
            let name = c.quoted("the group's name")?;
            let mark = read_mark(&mut c)?;
            if mark.group == Some(id) {
                return Err(format!("group {id} can't be in itself"));
            }
            if edits.pieces.contains_key(&id) {
                return Err(format!("id {id} is a piece's already; a group needs an id of its own"));
            }
            if edits.groups.insert(id, Group { name, mark }).is_some() {
                return Err(format!("group {id} is given twice"));
            }
        }
        "editor" => {
            // `editor ID [in GROUP] [hide] [lock]` (after the piece's line): the editor's own words for a piece.
            let id: u32 = c.number("the piece's id")?;
            let mark = read_mark(&mut c)?;
            if mark == Mark::default() {
                return Err("an editor line says in GROUP, hide or lock".into());
            }
            if !edits.pieces.contains_key(&id) {
                return Err(format!("there is no piece {id} before this editor line"));
            }
            if edits.marks.insert(id, mark).is_some() {
                return Err(format!("piece {id} has two editor lines"));
            }
        }
        "animname" => {
            // `animname hero|ID NAME N`: a name for animation N of the hero or of an added character (after its line).
            let who = read_who(&mut c, "whose animation (hero or an added character's id)")?;
            let name = c.bare("the animation's name")?;
            if !anim_name_ok(&name) {
                return Err(format!("\"{name}\" can't name an animation (letters, digits and _, not first a digit; not stop, loop, wait or hero)"));
            }
            let n: u32 = c.number("the animation's number")?;
            if n >= 1000 {
                return Err("an animation's number is below 1000".into());
            }
            c.end()?;
            if let Some(id) = who.filter(|id| !edits.pieces.contains_key(id)) {
                return Err(format!("there is no piece {id} before this animname"));
            }
            if edits.anim_names.insert((who, name.clone()), n).is_some() {
                return Err(format!("{} has the animation name {name} twice", who_text(who)));
            }
        }
        "music" => {
            let key: i32 = c.number("the music")?;
            c.end()?;
            edits.level.get_or_insert_with(NewLevel::default).music = Some(key);
        }
        "base" => {
            let pack: u32 = c.number("the disc world whose land it is built on")?;
            // Part 102: `script` keeps the land's own level script.
            let keep = c.peek_bare() == Some("script");
            if keep {
                c.at += 1;
            }
            c.end()?;
            let level = edits.level.get_or_insert_with(NewLevel::default);
            level.base = Some(pack);
            level.keep_script = keep;
        }
        // Part 102: a part of the land's own script switched off (`script trigger N off`, `script character REGION
        // RECORD off`).
        "script" => {
            let off = &mut edits.level.get_or_insert_with(NewLevel::default).script_off;
            match c.peek_bare() {
                Some("trigger") => {
                    c.at += 1;
                    let n: u32 = c.number("the land's trigger (--level-script-info lists them)")?;
                    c.expect("off")?;
                    c.end()?;
                    if !off.triggers.insert(n) {
                        return Err(format!("the land's trigger {n} is switched off twice"));
                    }
                }
                Some("character") => {
                    c.at += 1;
                    let region: u32 = c.number("the character's region")?;
                    let record: u32 = c.number("its record")?;
                    c.expect("off")?;
                    c.end()?;
                    if !off.characters.insert((region, record)) {
                        return Err(format!("the land's character {region} {record} is switched off twice"));
                    }
                }
                _ => return Err("script is followed by trigger N off or character REGION RECORD off".into()),
            }
        }
        // Part 104: the world is an inside, entered from another world's door as the game enters its interiors.
        "interior" => {
            c.end()?;
            edits.level.get_or_insert_with(NewLevel::default).interior = true;
        }
        // Part 104: the user's world beyond one of this one's edges, edge to edge.
        "join" => {
            let pack: u32 = c.number("the user's world beyond the edge")?;
            let w = c.bare("an edge (north, south, east or west)")?;
            c.end()?;
            let edge = Edge::from_word(&w).ok_or_else(|| format!("\"{w}\" isn't an edge (north, south, east or west)"))?;
            let level = edits.level.get_or_insert_with(NewLevel::default);
            if let Some(was) = level.joins.insert(edge, pack) {
                return Err(format!("the world's {} edge joins world {was} already", edge.word()));
            }
        }
        "terrain" => {
            let cell: f32 = c.number("how far apart the terrain's points are")?;
            c.end()?;
            if !crate::terrain::CELLS.contains(&cell) {
                return Err(format!("a terrain's points are 1, 2, 4 or 8 units apart, not {cell}"));
            }
            if edits.terrain.is_some() {
                return Err("the world has a terrain line already".into());
            }
            edits.terrain = Some(Terrain::new(cell));
        }
        "layer" => {
            let n: u32 = c.number("the layer's number")?;
            if !(1..=crate::terrain::LAYERS).contains(&n) {
                return Err(format!("the terrain's layers are 1 to {} (0 is the floor's own look)", crate::terrain::LAYERS));
            }
            let (look, texture) = read_ground_look(&mut c)?;
            let mut repeat = crate::terrain::default_repeat(texture.is_some());
            if c.peek_bare() == Some("repeat") {
                c.at += 1;
                repeat = read_repeat(&mut c)?;
            }
            c.end()?;
            let t = edits.terrain.as_mut().ok_or("a layer line comes after the world's terrain line (terrain CELL)")?;
            if t.layers.insert(n, Layer { look, texture, repeat }).is_some() {
                return Err(format!("the terrain has a layer {n} already"));
            }
        }
        "light" => {
            let pack: u32 = c.number("the disc world whose lights it takes")?;
            c.end()?;
            edits.level.get_or_insert_with(NewLevel::default).light = Some(pack);
        }
        "haze" => {
            let h = read_haze(&mut c)?;
            c.end()?;
            if h == Haze::Off {
                return Err("a world with no haze has no haze line (haze off is for events)".into());
            }
            edits.level.get_or_insert_with(NewLevel::default).haze = Some(h);
        }
        "ground" => {
            let w = c.bare("a ground")?;
            c.end()?;
            let k = GROUNDS.iter().position(|g| *g == w).ok_or_else(|| format!("\"{w}\" isn't a ground ({})", GROUNDS.join(", ")))?;
            edits.level.get_or_insert_with(NewLevel::default).ground = k as u32;
        }
        "sky" => {
            let k: u32 = c.number("the sky")?;
            c.end()?;
            if k == 0 {
                return Err(format!("the sky is 1 to {SKIES} (a dome), or a disc world whose sky it takes"));
            }
            edits.level.get_or_insert_with(NewLevel::default).sky = k;
        }
        "sun" => {
            let sun = read_sun(&mut c)?;
            c.end()?;
            edits.level.get_or_insert_with(NewLevel::default).sun = Some(sun);
        }
        "ambient" => {
            let a = read_rgb(&mut c, "the ambient light's colour")?;
            c.end()?;
            edits.level.get_or_insert_with(NewLevel::default).ambient = Some(a);
        }
        "start" => {
            let place = c.place()?;
            c.end()?;
            edits.start = Some(place);
        }
        "object" => {
            let index: u32 = c.number("the object number")?;
            let mut edit = ObjectEdit::default();
            if matches!(c.peek_bare(), Some("at" | "turn" | "size")) {
                edit.place = Some(c.place()?);
            }
            if c.peek_bare() == Some("hide") {
                c.at += 1;
                edit.hidden = true;
            }
            c.end()?;
            if edits.objects.insert(index, edit).is_some() {
                return Err(format!("object {index} is listed twice"));
            }
        }
        "scenery" => {
            let key = SceneryKey { tree: c.number("the tree")?, leaf: c.number("the leaf")?, piece: c.number("the piece")? };
            let mut edit = ObjectEdit::default();
            if matches!(c.peek_bare(), Some("at" | "turn" | "size")) {
                edit.place = Some(c.place()?);
            }
            if c.peek_bare() == Some("hide") {
                c.at += 1;
                edit.hidden = true;
            }
            c.end()?;
            if edits.scenery.insert(key, edit).is_some() {
                return Err(format!("scenery {} {} {} is listed twice", key.tree, key.leaf, key.piece));
            }
        }
        "node" => {
            let talk: u32 = c.number("the talk's id")?;
            let n: u32 = c.number("the node's number")?;
            if n == 0 {
                return Err("a talk's nodes are numbered from 1 (0 ends it)".into());
            }
            let node = read_node(&mut c)?;
            let Some(Piece::Talk(t)) = edits.pieces.get_mut(&talk) else {
                return Err(format!("node {n} is for talk {talk}, but there is no talk {talk} before this line"));
            };
            if t.nodes.contains_key(&n) {
                return Err(format!("talk {talk} has node {n} twice"));
            }
            t.nodes.insert(n, node);
        }
        // A user's quest's step (part 49), after its quest's line.
        "step" => {
            let quest: u32 = c.number("the quest's id")?;
            let n: u32 = c.number("the step's number")?;
            if !(1..=QUEST_STEPS).contains(&n) {
                return Err(format!("a quest's steps are numbered 1 to {QUEST_STEPS}"));
            }
            let step = read_step(&mut c)?;
            c.end()?;
            let Some(Piece::Quest(q)) = edits.pieces.get_mut(&quest) else {
                return Err(format!("step {n} is for quest {quest}, but there is no quest {quest} before this line"));
            };
            if q.steps.contains_key(&n) {
                return Err(format!("quest {quest} has step {n} twice"));
            }
            q.steps.insert(n, step);
        }
        "add" | "solid" | "event" | "point" | "path" | "savepoint" | "door" | "chest" | "breakable" | "hill" | "water" | "camera" | "cut" | "boss" | "lamp" | "hazezone" | "lightzone" | "fall" | "paint" | "talk" | "spawner" | "shop" | "hazard" | "plants" | "effect" | "musiczone" | "wheel" | "trial" | "find" | "targets" | "delivery" | "shrine" | "ladder" | "climbwall" | "ledge" | "grabline" | "anchor" | "mover" | "block" | "plate" | "hitswitch" | "statue" | "gate" | "reaction" | "dig" | "quest" | "book" | "sign" | "mapicon" | "mode" | "list" => {
            let id: u32 = c.number("the id")?;
            if id == 0 {
                return Err("ids start at 1".into());
            }
            if edits.pieces.contains_key(&id) {
                return Err(format!("id {id} is used twice"));
            }
            if edits.groups.contains_key(&id) {
                return Err(format!("id {id} is group {id}'s; a piece needs an id of its own"));
            }
            let piece = match keyword.as_str() {
                "add" => {
                    let thing = match c.bare("what to add")?.as_str() {
                        "model" => Thing::Model { pack: c.number("the pack")?, object: c.number("the object")? },
                        "character" => Thing::Character { region: c.number("the region")?, ordinal: c.number("the record")? },
                        "item" => Thing::Item { id: c.number("the item")? },
                        "scenery" => {
                            let pack = c.number("the pack")?;
                            if c.peek_bare() == Some("near") {
                                c.at += 1;
                                let at = [c.float("the point's x")?, c.float("the point's z")?];
                                let radius = c.float("how far round it")?;
                                if !(SCENERY_NEAR.0..=SCENERY_NEAR.1).contains(&radius) {
                                    return Err(format!("scenery near a point reaches {} to {} round it", SCENERY_NEAR.0, SCENERY_NEAR.1));
                                }
                                let walls = if c.peek_bare() == Some("walls") {
                                    c.at += 1;
                                    let w = [c.float("the footprint's width")?, c.float("its depth")?, c.float("its turn")?];
                                    if !(w[0] > 0.0 && w[1] > 0.0 && w[0].max(w[1]) <= 2.0 * SCENERY_NEAR.1) {
                                        return Err(format!("a copy's walls are a footprint 0 to {} across", 2.0 * SCENERY_NEAR.1));
                                    }
                                    Some(w)
                                } else {
                                    None
                                };
                                Thing::SceneryNear { pack, at, radius, walls }
                            } else {
                                Thing::Scenery { pack, tree: c.number("the tree")?, leaf: c.number("the leaf")?, piece: c.number("the piece")? }
                            }
                        }
                        w => return Err(format!("can't add \"{w}\"")),
                    };
                    let place = c.place()?;
                    let mut solid = Collide::Own;
                    if c.peek_bare() == Some("solid") {
                        c.at += 1;
                        let w = c.bare("own, box or off")?;
                        solid = Collide::from_word(&w).ok_or_else(|| format!("\"{w}\" isn't how a model is solid (own, box or off)"))?;
                        if !matches!(thing, Thing::Model { .. } | Thing::Scenery { .. } | Thing::SceneryNear { .. }) {
                            return Err("only a model or scenery is made solid this way (put a solid where it should stop the hero)".into());
                        }
                    }
                    let mut walks = None;
                    if c.peek_bare() == Some("walks") {
                        c.at += 1;
                        walks = Some(c.number("the path's id")?);
                        if !matches!(thing, Thing::Character { .. }) {
                            return Err("only a character walks a path".into());
                        }
                    }
                    let mut emerge = None;
                    if c.peek_bare() == Some("emerge") {
                        c.at += 1;
                        let d = c.float("how near the hero comes")?;
                        if !matches!(thing, Thing::Character { .. }) {
                            return Err("only a character comes up from the ground".into());
                        }
                        if walks.is_some() {
                            return Err("a character that comes up from the ground doesn't walk a path".into());
                        }
                        if !(EMERGE_DISTANCE.0..=EMERGE_DISTANCE.1).contains(&d) {
                            return Err(format!("a character comes up as the hero comes {} to {} units near", EMERGE_DISTANCE.0, EMERGE_DISTANCE.1));
                        }
                        emerge = Some(d);
                    }
                    let own = c.peek_bare() == Some("own");
                    if own {
                        c.at += 1;
                        if !matches!(thing, Thing::Character { .. }) {
                            return Err("only a character acts as the game placed it (own)".into());
                        }
                    }
                    // `own stay [R]` (part 62): its own talk and looks, standing where it is put or within R of it.
                    let mut stay = None;
                    if own && c.peek_bare() == Some("stay") {
                        c.at += 1;
                        let r = match c.peek_bare().map(str::parse::<f32>) {
                            Some(Ok(r)) => {
                                c.at += 1;
                                r
                            }
                            _ => 0.0,
                        };
                        if !(0.0..=STAY_RADIUS).contains(&r) {
                            return Err(format!("a character stays within 0 to {STAY_RADIUS} units of its place"));
                        }
                        if walks.is_some() {
                            return Err("a character that walks a path doesn't stay (walks or own stay, not both)".into());
                        }
                        stay = Some(r);
                    }
                    let fight = read_fight(&mut c)?;
                    if fight != Fight::default() && !matches!(thing, Thing::Character { .. }) {
                        return Err("only a character drops things, has an alarm group or stays defeated".into());
                    }
                    let sale = read_sale(&mut c)?;
                    if sale.is_some() && !matches!(thing, Thing::Item { .. }) {
                        return Err("only an item is for sale (price P)".into());
                    }
                    let hidden = c.peek_bare() == Some("hide");
                    if hidden {
                        c.at += 1;
                    }
                    c.end()?;
                    Piece::Added(Added { thing, place, hidden, walks, emerge, solid, own, stay, fight, sale })
                }
                "path" => {
                    let w = c.bare("a path's look")?;
                    let look = PATH_LOOKS.iter().position(|g| *g == w).ok_or_else(|| format!("\"{w}\" isn't a path's look ({})", PATH_LOOKS.join(", ")))? as u32;
                    if c.bare("width")? != "width" {
                        return Err("expected \"width\" after the look".into());
                    }
                    let width = c.float("the width")?;
                    if !(PATH_WIDTH.0..=PATH_WIDTH.1).contains(&width) {
                        return Err(format!("a path's width is {} to {}", PATH_WIDTH.0, PATH_WIDTH.1));
                    }
                    let closed = c.peek_bare() == Some("loop");
                    if closed {
                        c.at += 1;
                    }
                    let place = c.place()?;
                    if c.bare("points")? != "points" {
                        return Err("expected \"points\"".into());
                    }
                    let mut points = Vec::new();
                    while !c.done() {
                        points.push(c.three("a point")?);
                    }
                    if !(2..=PATH_POINTS).contains(&points.len()) {
                        return Err(format!("a path has 2 to {PATH_POINTS} points"));
                    }
                    Piece::Path(Path { place, points, look, width, closed })
                }
                "solid" => {
                    let shape = if c.peek_bare() == Some("steps") {
                        c.at += 1;
                        Shape::Steps
                    } else {
                        c.shape().map_err(|_| "a solid is a box, ramp, cylinder or steps".to_string())?
                    };
                    let place = c.place()?;
                    let invisible = c.peek_bare() == Some("invisible");
                    if invisible {
                        c.at += 1;
                    }
                    c.end()?;
                    Piece::Solid(Solid { shape, place, invisible })
                }
                "point" => {
                    let place = c.place()?;
                    let sound = if c.peek_bare() == Some("sound") {
                        c.at += 1;
                        Some(read_point_sound(&mut c)?)
                    } else {
                        None
                    };
                    c.end()?;
                    Piece::Point(Point { place, sound })
                }
                "savepoint" => {
                    let place = c.place()?;
                    c.end()?;
                    Piece::Save(SavePoint { place })
                }
                "door" => {
                    let to = match c.bare("go, warp or land")?.as_str() {
                        "go" => Action::Go { pack: c.number("the pack")?, point: c.number("the point")? },
                        "warp" => Action::Warp { pack: c.number("the pack")?, entry: c.number("the entry")? },
                        // Part 59: the land's own door DOOR (a world built on a disc world's land).
                        "land" => Action::LandDoor { door: c.number("the land's door")? },
                        w => return Err(format!("a door goes (go PACK POINT, warp PACK ENTRY, or land DOOR), not \"{w}\"")),
                    };
                    let exit = c.peek_bare() == Some("exit");
                    if exit {
                        c.at += 1;
                    }
                    let touch = c.peek_bare() == Some("touch");
                    if touch {
                        c.at += 1;
                    }
                    let place = c.place()?;
                    c.end()?;
                    Piece::Door(Door { place, to, exit, touch })
                }
                "mapicon" => {
                    let (kind, label) = read_map_icon(&mut c)?;
                    let place = c.place()?;
                    c.end()?;
                    Piece::MapIcon(MapIcon { place, kind, label })
                }
                "chest" => {
                    let (pack, group) = (c.number("the chest's world")?, c.number("the chest's group")?);
                    let reward = match c.peek_bare() {
                        Some("item") => {
                            c.at += 1;
                            Reward::Item { id: c.number("the item")?, count: c.number("how many")? }
                        }
                        Some("money") => {
                            c.at += 1;
                            Reward::Money(c.number("the NeoPoints")?)
                        }
                        _ => Reward::Nothing,
                    };
                    let key = if c.peek_bare() == Some("key") {
                        c.at += 1;
                        c.number("the key item")?
                    } else {
                        0
                    };
                    let mut shot = ChestShot::Own;
                    if c.peek_bare() == Some("camera") {
                        c.at += 1;
                        shot = match c.peek_bare() {
                            Some("own") => {
                                c.at += 1;
                                ChestShot::Own
                            }
                            Some("off") => {
                                c.at += 1;
                                ChestShot::Off
                            }
                            _ => {
                                let first = c.number("the camera's id (or own, or off)")?;
                                let second = if c.peek_bare().is_some_and(|w| w.parse::<u32>().is_ok()) { Some(c.number("the second camera's id")?) } else { None };
                                ChestShot::Cameras(first, second)
                            }
                        };
                    }
                    let place = c.place()?;
                    c.end()?;
                    Piece::Chest(Chest { pack, group, place, reward, key, shot })
                }
                "breakable" => {
                    let (pack, index) = (c.number("the breakable's world")?, c.number("the breakable's number")?);
                    let reward = match c.peek_bare() {
                        Some("item") => {
                            c.at += 1;
                            Reward::Item { id: c.number("the item")?, count: c.number("how many")? }
                        }
                        Some("money") => {
                            c.at += 1;
                            Reward::Money(c.number("the NeoPoints")?)
                        }
                        _ => Reward::Nothing,
                    };
                    let once = c.peek_bare() == Some("once");
                    if once {
                        c.at += 1;
                    }
                    let mut after = None;
                    if c.peek_bare() == Some("after") {
                        c.at += 1;
                        after = Some(c.number("the breakable it comes after")?);
                    }
                    let mut element = None;
                    if c.peek_bare() == Some("element") {
                        c.at += 1;
                        let w = c.bare("the element")?;
                        element = Some(element_kind(&w).filter(|k| (0..=6).contains(k) && w != "none").ok_or_else(|| format!("a breakable's element is {}, not \"{w}\"", ELEMENTS[..7].join(", ")))?);
                    }
                    let place = c.place()?;
                    c.end()?;
                    Piece::Breakable(Breakable { pack, index, place, reward, once, after, element })
                }
                "hill" => {
                    let w = c.bare("a hill's shape")?;
                    let shape = HILL_SHAPES.iter().position(|g| *g == w).ok_or_else(|| format!("\"{w}\" isn't a hill's shape ({})", HILL_SHAPES.join(", ")))? as u32;
                    let place = c.place()?;
                    c.end()?;
                    Piece::Hill(Hill { place, shape })
                }
                "water" => {
                    let deep = match c.bare("wade or deep")?.as_str() {
                        "wade" => false,
                        "deep" => true,
                        w => return Err(format!("water is \"wade\" or \"deep\", not \"{w}\"")),
                    };
                    let mut back = None;
                    if c.peek_bare() == Some("back") {
                        c.at += 1;
                        back = Some(c.number("the point")?);
                    }
                    let mut look = None;
                    if c.peek_bare() == Some("look") {
                        c.at += 1;
                        look = Some(c.number("the world")?);
                    }
                    let mut flow = None;
                    if c.peek_bare() == Some("flow") {
                        c.at += 1;
                        flow = Some(read_flow(&mut c)?);
                    }
                    let place = c.place()?;
                    c.end()?;
                    Piece::Water(Water { place, deep, back, look, flow })
                }
                "cut" => {
                    let mut back = None;
                    if c.peek_bare() == Some("back") {
                        c.at += 1;
                        back = Some(c.number("the point")?);
                    }
                    let (mut objects, mut boxes) = (false, false);
                    loop {
                        match c.peek_bare() {
                            Some("objects") => objects = true,
                            Some("boxes") => boxes = true,
                            _ => break,
                        }
                        c.at += 1;
                    }
                    let place = c.place()?;
                    c.end()?;
                    Piece::Cut(Cut { place, back, objects, boxes })
                }
                "paint" => {
                    let p = read_paint(&mut c)?;
                    let place = c.place()?;
                    c.end()?;
                    Piece::Paint(Paint { place, ..p })
                }
                "boss" => {
                    let w = c.bare("the boss fight")?;
                    let fight = BOSS_FIGHTS.iter().position(|k| *k == w).ok_or_else(|| format!("\"{w}\" isn't a boss fight ({})", BOSS_FIGHTS.join(", ")))? as u32;
                    let mut b = Boss { fight, place: Place::default(), near: BOSS_NEAR, back: None, kit: false, hidden: false };
                    loop {
                        match c.peek_bare() {
                            Some("near") => {
                                c.at += 1;
                                b.near = c.float("how near the hero comes")?;
                                if !(0.0..=BOSS_NEAR_MOST).contains(&b.near) {
                                    return Err(format!("a boss fight starts as the hero comes 0 to {BOSS_NEAR_MOST} units near (0: only a fight action starts it)"));
                                }
                            }
                            Some("back") => {
                                c.at += 1;
                                b.back = Some(c.number("the point")?);
                            }
                            Some("kit") => {
                                c.at += 1;
                                b.kit = true;
                            }
                            _ => break,
                        }
                    }
                    b.place = c.place()?;
                    b.place.size = [1.0; 3];
                    if c.peek_bare() == Some("hide") {
                        c.at += 1;
                        b.hidden = true;
                    }
                    c.end()?;
                    Piece::Boss(b)
                }
                "lamp" => Piece::Lamp(read_lamp(&mut c)?),
                "effect" => Piece::Effect(read_effect(&mut c)?),
                "dig" => Piece::Dig(read_dig(&mut c)?),
                "wheel" | "trial" | "find" | "targets" | "delivery" | "shrine" => Piece::Game(read_game(&mut c, &keyword)?),
                "musiczone" => Piece::MusicZone(read_music_zone(&mut c)?),
                "ladder" | "climbwall" | "ledge" | "grabline" | "anchor" => Piece::Climb(read_climb(&mut c, &keyword)?),
                "mover" => Piece::Mover(read_mover(&mut c)?),
                "quest" => {
                    let mut q = read_quest(&mut c)?;
                    q.place = c.place()?;
                    q.place.size = [1.0; 3];
                    c.end()?;
                    Piece::Quest(q)
                }
                "book" => Piece::Book(read_book(&mut c)?),
                "sign" => Piece::Sign(read_sign(&mut c)?),
                "mode" => Piece::Mode(read_mode(&mut c)?),
                // Part 88: a list of pieces to pick from.
                "list" => {
                    let members = read_members(&mut c)?;
                    let mut place = c.place()?;
                    place.size = [1.0; 3];
                    c.end()?;
                    Piece::List(PieceList { place, members })
                }
                "block" | "plate" | "hitswitch" | "statue" | "gate" | "reaction" => Piece::Puzzle(read_puzzle(&mut c, &keyword)?),
                "hazezone" => Piece::HazeZone(read_haze_zone(&mut c)?),
                "lightzone" => Piece::LightZone(read_light_zone(&mut c)?),
                "spawner" => Piece::Spawner(read_spawner(&mut c)?),
                "shop" => Piece::Shop(read_shop(&mut c)?),
                "hazard" => Piece::Hazard(read_hazard(&mut c)?),
                "plants" => {
                    let mut p = read_plants(&mut c)?;
                    p.place = c.place()?;
                    if c.peek_bare() == Some("spots") {
                        c.at += 1;
                        while !c.done() {
                            let at = c.three("a spot's place")?;
                            let yaw = c.float("a spot's yaw")?;
                            let scale = c.float("a spot's scale")?;
                            if scale <= 0.0 {
                                return Err("a spot's scale must be above 0".into());
                            }
                            p.spots.push(Spot { at, yaw, scale });
                        }
                    }
                    c.end()?;
                    Piece::Plants(p)
                }
                "fall" => Piece::Fall(read_fall(&mut c)?),
                "camera" => {
                    let mut fov = CAMERA_FOV;
                    if c.peek_bare() == Some("fov") {
                        c.at += 1;
                        fov = c.float("the field of view")?;
                        if !(CAMERA_FOVS.0..=CAMERA_FOVS.1).contains(&fov) {
                            return Err(format!("a camera's field of view is {} to {} degrees", CAMERA_FOVS.0, CAMERA_FOVS.1));
                        }
                    }
                    let mut place = c.place()?;
                    place.size = [1.0; 3];
                    c.end()?;
                    Piece::Camera(Camera { place, fov })
                }
                "talk" => {
                    let who = if c.peek_bare() == Some("town") {
                        c.at += 1;
                        TalkWho::Town(c.quoted("the townsfolk's name")?)
                    } else {
                        TalkWho::Added(c.number("the character's id")?)
                    };
                    let mut place = c.place()?;
                    place.size = [1.0; 3];
                    let mut talk = Talk { who, place, once: Once::Always, tests: Vec::new(), nodes: BTreeMap::new() };
                    loop {
                        match c.peek_bare() {
                            Some("once") => {
                                c.at += 1;
                                talk.once = Once::Visit;
                                if c.peek_bare() == Some("ever") {
                                    c.at += 1;
                                    talk.once = Once::Ever;
                                }
                            }
                            Some("if") => {
                                c.at += 1;
                                talk.tests.push(read_test(&mut c)?);
                                while c.peek_bare() == Some("and") {
                                    c.at += 1;
                                    talk.tests.push(read_test(&mut c)?);
                                }
                            }
                            _ => break,
                        }
                    }
                    c.end()?;
                    Piece::Talk(talk)
                }
                _ => {
                    let tw = c.peek_bare().unwrap_or("").to_string();
                    if !has_form(TRIGGER_FORMS, &tw) {
                        return Err(format!("an event is a {}", form_words(TRIGGER_FORMS)));
                    }
                    let (trigger, shape) = match c.peek_bare() {
                        Some("talk") => {
                            c.at += 1;
                            if c.peek_bare() == Some("town") {
                                c.at += 1;
                                (Trigger::Town(c.quoted("the townsfolk's name")?), Shape::Box)
                            } else {
                                (Trigger::Talk(c.number("the character's id")?), Shape::Box)
                            }
                        }
                        Some("locked") => {
                            c.at += 1;
                            (Trigger::Locked(c.number("the chest's id")?), Shape::Box)
                        }
                        Some("pickup") => {
                            c.at += 1;
                            (Trigger::Pickup(c.number("the item's id")?), Shape::Box)
                        }
                        Some("defeat") => {
                            c.at += 1;
                            (Trigger::Defeat(c.number("the character's id")?), Shape::Box)
                        }
                        Some("enter") => {
                            c.at += 1;
                            (Trigger::Enter, Shape::Box)
                        }
                        Some("when") => {
                            c.at += 1;
                            (Trigger::When, Shape::Box)
                        }
                        Some("timer") => {
                            c.at += 1;
                            (Trigger::Timer(value_name(&mut c)?), Shape::Box)
                        }
                        Some("broken") => {
                            c.at += 1;
                            (Trigger::Broken(c.number("the breakable's id")?), Shape::Box)
                        }
                        Some("cleared") => {
                            c.at += 1;
                            let id = c.number("the spawner's id")?;
                            let wave = match c.peek_bare().map(str::parse::<u32>) {
                                Some(Ok(w)) => {
                                    c.at += 1;
                                    if w == 0 {
                                        return Err("a spawner's waves are counted from 1".into());
                                    }
                                    Some(w)
                                }
                                _ => None,
                            };
                            (Trigger::Cleared { id, wave }, Shape::Box)
                        }
                        Some("bought") => {
                            c.at += 1;
                            let what = match c.peek_bare().map(str::parse::<u32>) {
                                Some(Ok(t)) => {
                                    c.at += 1;
                                    Some(t)
                                }
                                _ => None,
                            };
                            (Trigger::Bought(what), Shape::Box)
                        }
                        Some("won") => {
                            c.at += 1;
                            (Trigger::Won(c.number("the game's id")?), Shape::Box)
                        }
                        Some("lost") => {
                            c.at += 1;
                            (Trigger::Lost(c.number("the game's id")?), Shape::Box)
                        }
                        Some("used") => {
                            c.at += 1;
                            let item = match c.peek_bare().map(str::parse::<u32>) {
                                Some(Ok(t)) => {
                                    c.at += 1;
                                    Some(t)
                                }
                                _ => None,
                            };
                            let instead = c.peek_bare() == Some("instead");
                            if instead {
                                c.at += 1;
                            }
                            (Trigger::Used { item, instead }, Shape::Box)
                        }
                        Some("dug") => {
                            c.at += 1;
                            (Trigger::Dug(c.number("the dig site's id")?), Shape::Box)
                        }
                        Some("switched") => {
                            c.at += 1;
                            let id = c.number("the puzzle piece's id")?;
                            let on = match c.peek_bare() {
                                Some("on") => Some(true),
                                Some("off") => Some(false),
                                _ => None,
                            };
                            if on.is_some() {
                                c.at += 1;
                            }
                            (Trigger::Switched { id, on }, Shape::Box)
                        }
                        Some("petpet") => {
                            c.at += 1;
                            let kind = match c.peek_bare().map(str::parse::<u8>) {
                                Some(Ok(k)) if k <= 9 => {
                                    c.at += 1;
                                    Some(k)
                                }
                                Some(Ok(k)) => return Err(format!("a petpet's kind is 0 to 9 (a hero's is 0, 1, 3, 6 or 7), not {k}")),
                                _ => None,
                            };
                            (Trigger::Petpet(kind), Shape::Box)
                        }
                        // Part 87: a button pressed or held, by its action's word.
                        Some("button") => {
                            c.at += 1;
                            (read_button(&mut c)?, Shape::Box)
                        }
                        // Part 88: a value run out.
                        Some("out") => {
                            c.at += 1;
                            (Trigger::Out(value_name(&mut c)?), Shape::Box)
                        }
                        // Part 89: a copy's time run out, by the piece it copies.
                        Some("gone") => {
                            c.at += 1;
                            (Trigger::Gone(c.number("the piece's id")?), Shape::Box)
                        }
                        // Part 90: two things touching, and a piece's hits.
                        Some("touch") => {
                            c.at += 1;
                            (read_touch(&mut c)?, Shape::Box)
                        }
                        Some("hit") if c.words.get(c.at + 1).is_some_and(|w| matches!(w, Word::Bare(n) if n.parse::<u32>().is_ok())) => {
                            c.at += 1;
                            (read_hit_piece(&mut c)?, Shape::Box)
                        }
                        Some("died") => {
                            c.at += 1;
                            let spare = c.peek_bare() == Some("spare");
                            if spare {
                                c.at += 1;
                            }
                            (Trigger::Died { spare }, Shape::Box)
                        }
                        // Part 50: Square pressed in the area, its prompt's words first.
                        Some("press") => {
                            c.at += 1;
                            let words = prompt_words(&mut c)?;
                            let shape = c.shape()?;
                            if shape == Shape::Ramp {
                                return Err("an event area is a box or a cylinder".into());
                            }
                            (Trigger::Press(words), shape)
                        }
                        Some("leave" | "enters" | "hit") => {
                            let trigger = match c.bare("a trigger")?.as_str() {
                                "leave" => Trigger::Leave,
                                "hit" => Trigger::Hit,
                                _ => Trigger::Enters(c.number("the character's id")?),
                            };
                            let shape = c.shape()?;
                            if shape == Shape::Ramp {
                                return Err("an event area is a box or a cylinder".into());
                            }
                            (trigger, shape)
                        }
                        _ => {
                            let shape = c.shape().map_err(|_| "an event is a box, cylinder, leave, enters, hit, press, talk, pickup, defeat, locked, broken, cleared, bought, died, won, lost, used, switched, dug, petpet, button, out, gone, touch, enter, when or timer".to_string())?;
                            if shape == Shape::Ramp {
                                return Err("an event area is a box or a cylinder".into());
                            }
                            (Trigger::Area, shape)
                        }
                    };
                    let mut place = c.place()?;
                    if !trigger.has_area() {
                        place.size = [1.0; 3];
                    }
                    let mut event = Event { trigger, shape, place, once: Once::Always, tests: Vec::new(), actions: Vec::new() };
                    loop {
                        match c.peek_bare() {
                            Some("once") => {
                                c.at += 1;
                                event.once = Once::Visit;
                                if c.peek_bare() == Some("ever") {
                                    c.at += 1;
                                    event.once = Once::Ever;
                                }
                            }
                            Some("if") => {
                                c.at += 1;
                                event.tests.push(read_test(&mut c)?);
                                while c.peek_bare() == Some("and") {
                                    c.at += 1;
                                    event.tests.push(read_test(&mut c)?);
                                }
                            }
                            _ => break,
                        }
                    }
                    if !c.done() {
                        if c.bare("do")? != "do" {
                            return Err("expected \"do\" before the actions".into());
                        }
                        loop {
                            event.actions.push(read_action(&mut c)?);
                            match c.peek() {
                                Some(Word::Semi) => c.at += 1,
                                None => break,
                                _ => return Err("put \";\" between actions".into()),
                            }
                        }
                    }
                    Piece::Event(event)
                }
            };
            edits.pieces.insert(id, piece);
        }
        w => return Err(format!("unknown line \"{w}\"")),
    }
    Ok(())
}

/// A `node` line after its talk's id and number: `SPEAKER "TEXT" [emote E] [hero E] [then N | ask "A" N "B" N ...]
/// [do ACTIONS]`, SPEAKER being `hero`, `none` or a name in quotes.
fn read_node(c: &mut Cursor) -> Result<Node, String> {
    let speaker = match c.peek() {
        Some(Word::Bare(w)) if w == "hero" => Speaker::Hero,
        Some(Word::Bare(w)) if w == "none" => Speaker::None,
        Some(Word::Quoted(n)) => Speaker::Named(n.clone()),
        _ => return Err("expected who says it: hero, none or a name in double quotes".into()),
    };
    c.at += 1;
    let text = c.quoted("the line")?;
    let mut node = Node { speaker, text, emote: None, hero_emote: None, next: NodeNext::End, actions: Vec::new() };
    loop {
        match c.peek_bare() {
            Some("emote") => {
                c.at += 1;
                node.emote = Some(c.number("the character's emote")?);
            }
            Some("hero") => {
                c.at += 1;
                node.hero_emote = Some(c.number("the hero's emote")?);
            }
            Some("then") => {
                c.at += 1;
                node.next = NodeNext::Then(c.number("the next node")?);
            }
            Some("ask") => {
                c.at += 1;
                let mut choices = Vec::new();
                while matches!(c.peek(), Some(Word::Quoted(_))) {
                    let label = c.quoted("a choice")?;
                    let to: u32 = c.number("the node the choice goes to (0 ends the talk)")?;
                    choices.push((label, to));
                }
                if !(2..=MOST_CHOICES).contains(&choices.len()) {
                    return Err(format!("a node asks 2 to {MOST_CHOICES} choices, each \"WORDS\" NODE"));
                }
                node.next = NodeNext::Ask(choices);
            }
            _ => break,
        }
    }
    if !c.done() {
        if c.bare("do")? != "do" {
            return Err("expected then, ask or do".into());
        }
        loop {
            node.actions.push(read_action(c)?);
            match c.peek() {
                Some(Word::Semi) => c.at += 1,
                None => break,
                _ => return Err("put \";\" between actions".into()),
            }
        }
    }
    Ok(node)
}

/// A node read from its words as `node_text` writes them (the editor's Inspector types a node's line whole).
pub fn read_node_text(text: &str) -> Result<Node, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let node = read_node(&mut c)?;
    c.end()?;
    Ok(node)
}

/// A node as the file writes it, after `node TALK N `.
pub fn node_text(n: &Node) -> String {
    let mut s = match &n.speaker {
        Speaker::None => "none".to_string(),
        Speaker::Hero => "hero".to_string(),
        Speaker::Named(name) => quote(name),
    };
    s.push(' ');
    s.push_str(&quote(&n.text));
    if let Some(e) = n.emote {
        let _ = write!(s, " emote {e}");
    }
    if let Some(e) = n.hero_emote {
        let _ = write!(s, " hero {e}");
    }
    match &n.next {
        NodeNext::End => {}
        NodeNext::Then(m) => {
            let _ = write!(s, " then {m}");
        }
        NodeNext::Ask(choices) => {
            s.push_str(" ask");
            for (label, to) in choices {
                let _ = write!(s, " {} {to}", quote(label));
            }
        }
    }
    if !n.actions.is_empty() {
        s.push_str(" do ");
        let words: Vec<String> = n.actions.iter().map(action_text).collect();
        s.push_str(&words.join("; "));
    }
    s
}

/// Prizes as a line writes them: ` reward money N`, ` reward item ID N`, ` reward flag N`, each with its own `reward`.
pub fn prizes_text(prizes: &[Prize]) -> String {
    let mut s = String::new();
    for p in prizes {
        let _ = match p {
            Prize::Money(n) => write!(s, " reward money {n}"),
            Prize::Item { id, n } => write!(s, " reward item {id} {n}"),
            Prize::Flag(f) => write!(s, " reward flag {f}"),
        };
    }
    s
}

/// A prize after its `reward`: `money N`, `item ID [N]` (one when N is left out) or `flag N`.
fn read_prize(c: &mut Cursor) -> Result<Prize, String> {
    match c.bare("money, item or flag")?.as_str() {
        "money" => {
            let n: u32 = c.number("the NeoPoints")?;
            if n == 0 {
                return Err("a reward of money is 1 NeoPoint or more".into());
            }
            Ok(Prize::Money(n))
        }
        "item" => {
            let id = c.number("the item")?;
            let n = if c.peek_bare().is_some_and(|w| w.parse::<u32>().is_ok()) { c.number("how many")? } else { 1 };
            if n == 0 {
                return Err("a reward of an item gives 1 or more".into());
            }
            Ok(Prize::Item { id, n })
        }
        "flag" => Ok(Prize::Flag(c.number("the flag number")?)),
        w => Err(format!("a reward is money N, item ID N or flag N, not \"{w}\"")),
    }
}

/// A user's quest's settings as its line writes them between its id and its place (what the Inspector types whole):
/// `"NAME" [side] [about "TEXT"] [reward ...]...`.
pub fn quest_settings(q: &UserQuest) -> String {
    let mut s = quote(&q.name);
    if q.side {
        s.push_str(" side");
    }
    if !q.about.is_empty() {
        let _ = write!(s, " about {}", quote(&q.about));
    }
    s.push_str(&prizes_text(&q.rewards));
    s
}

/// A quest's settings (`quest_settings`), its place and steps left empty.
fn read_quest(c: &mut Cursor) -> Result<UserQuest, String> {
    let name = c.quoted("the quest's name")?;
    if name.trim().is_empty() {
        return Err("a quest's name has some words in it".into());
    }
    let mut q = UserQuest { name, side: false, about: String::new(), rewards: Vec::new(), place: Place::default(), steps: BTreeMap::new() };
    loop {
        match c.peek_bare() {
            Some("side") => {
                c.at += 1;
                q.side = true;
            }
            Some("about") => {
                c.at += 1;
                q.about = c.quoted("the words about the quest")?;
            }
            Some("reward") => {
                c.at += 1;
                q.rewards.push(read_prize(c)?);
            }
            _ => return Ok(q),
        }
    }
}

/// A step as its line writes it after `step QUEST N `: `"TEXT" [in WORLD] [marker ID] [reward ...]...`.
pub fn step_text(s: &QuestStep) -> String {
    let mut t = quote(&s.text);
    if let Some(w) = s.world {
        let _ = write!(t, " in {w}");
    }
    if let Some(m) = s.marker {
        let _ = write!(t, " marker {m}");
    }
    t.push_str(&prizes_text(&s.rewards));
    t
}

fn read_step(c: &mut Cursor) -> Result<QuestStep, String> {
    let mut s = QuestStep { text: c.quoted("the step's words")?, ..QuestStep::default() };
    loop {
        match c.peek_bare() {
            Some("in") => {
                c.at += 1;
                s.world = Some(c.number("the world the step is done in")?);
            }
            Some("marker") => {
                c.at += 1;
                s.marker = Some(c.number("the id of the piece the step points to")?);
            }
            Some("reward") => {
                c.at += 1;
                s.rewards.push(read_prize(c)?);
            }
            _ => return Ok(s),
        }
    }
}

/// A step read from its words as `step_text` writes them (the editor's Inspector types a step's line whole).
pub fn read_step_text(text: &str) -> Result<QuestStep, String> {
    let mut c = Cursor { words: words(text)?, at: 0 };
    let s = read_step(&mut c)?;
    c.end()?;
    Ok(s)
}

fn value_name(c: &mut Cursor) -> Result<String, String> {
    let w = c.bare("a value's name")?;
    if value_name_ok(&w) { Ok(w) } else { Err(format!("\"{w}\" can't name a value (letters, digits and _, not first a digit)")) }
}

fn op(c: &mut Cursor) -> Result<Op, String> {
    let w = c.bare("a comparison")?;
    Op::from_word(&w).ok_or_else(|| format!("\"{w}\" isn't a comparison (= != < <= > >=)"))
}

fn read_test(c: &mut Cursor) -> Result<Test, String> {
    let w = c.bare("a test")?;
    if !has_form(TEST_FORMS, &w) {
        return Err(format!("\"{w}\" isn't a test ({})", form_words(TEST_FORMS)));
    }
    match w.as_str() {
        "flag" => Ok(Test::Flag { flag: c.number("the flag number")?, on: c.on_off()? }),
        "value" => Ok(Test::Value { name: value_name(c)?, op: op(c)?, n: c.number("the number")? }),
        "item" => Ok(Test::Item { id: c.number("the item")?, op: op(c)?, n: c.number("the number")? }),
        "money" => Ok(Test::Money { op: op(c)?, n: c.number("the number")? }),
        "quest" => {
            let name = c.quoted("the quest's name")?;
            let is = match c.bare("new, active or done")?.as_str() {
                "new" => QuestIs::New,
                "active" => QuestIs::Active,
                "done" => QuestIs::Done,
                w => return Err(format!("a quest is new, active or done, not \"{w}\"")),
            };
            Ok(Test::Quest { name, is })
        }
        "step" => Ok(Test::Step { name: c.quoted("the quest's name")?, op: op(c)?, n: c.number("the step")? }),
        "alive" => Ok(Test::Alive { id: c.number("the spawner's or character's id")?, op: op(c)?, n: c.number("the number")? }),
        "hp" => {
            if c.peek_bare() == Some("hero") {
                c.at += 1;
                return Ok(Test::HeroHp { op: op(c)?, n: c.number("the number")? });
            }
            Ok(Test::Hp { id: c.number("the character's id or hero")?, op: op(c)?, n: c.number("the number")? })
        }
        "near" => {
            let id = c.number("the point's or added thing's id")?;
            let r = c.float("how near")?;
            if !(r > 0.0) {
                return Err("near takes a distance above 0".into());
            }
            Ok(Test::Near { id, r })
        }
        "hero" => match c.bare("tor or roberta")?.as_str() {
            "tor" => Ok(Test::Hero(0)),
            "roberta" => Ok(Test::Hero(1)),
            w => Err(format!("the hero is tor or roberta, not \"{w}\"")),
        },
        "chance" => {
            let n: u32 = c.number("the chance in 100")?;
            if n > 100 {
                return Err("a chance is 0 to 100 (in 100)".into());
            }
            Ok(Test::Chance(n))
        }
        "time" => Ok(Test::Time { op: op(c)?, s: c.number("the seconds")? }),
        "movie" => {
            let n = c.number("the movie")?;
            let seen = match c.bare("seen or unseen")?.as_str() {
                "seen" => true,
                "unseen" => false,
                w => return Err(format!("a movie is seen or unseen, not \"{w}\"")),
            };
            Ok(Test::Movie { n, seen })
        }
        "clock" => Ok(Test::Clock { op: op(c)?, s: c.number("the seconds")? }),
        "score" => Ok(Test::Score { id: c.number("the game's id")?, op: op(c)?, n: c.number("the number")? }),
        "mote" => {
            let word = read_mote_word(c);
            let w = c.bare("an element or none")?;
            let element = element_kind(&w).filter(|_| w != "any").ok_or_else(|| format!("a Mote's element is none, {}, not \"{w}\"", ELEMENTS[1..].join(", ")))?;
            Ok(Test::Mote { word, element })
        }
        "dig" => {
            let id = c.number("the dig site's id")?;
            let is = match c.bare("new, held or dug")?.as_str() {
                "new" => DigIs::New,
                "held" => DigIs::Held,
                "dug" => DigIs::Dug,
                w => return Err(format!("a dig site is new, held or dug, not \"{w}\"")),
            };
            Ok(Test::Dig { id, is })
        }
        "switch" => Ok(Test::Switch { id: c.number("the plate's, hit switch's or statue's id")?, on: c.on_off()? }),
        "gate" => {
            let id = c.number("the gate's id")?;
            let open = match c.bare("open or shut")?.as_str() {
                "open" => true,
                "shut" => false,
                w => return Err(format!("a gate test is gate ID open or gate ID shut, not \"{w}\"")),
            };
            Ok(Test::Gate { id, open })
        }
        "facing" => {
            let id = c.number("the statue's id")?;
            let degrees: i32 = c.number("the degrees (whole)")?;
            Ok(Test::Facing { id, degrees: degrees.rem_euclid(360) })
        }
        // Part 54: which petpet the hero has.
        "petpet" => match c.bare("none, any or a petpet's kind")?.as_str() {
            "none" => Ok(Test::Petpet(None)),
            "any" => Ok(Test::Petpet(Some(PET_ANY))),
            w => w.parse::<u8>().ok().filter(|k| *k <= 9).map(|k| Test::Petpet(Some(k))).ok_or_else(|| format!("a petpet is none, any or a kind (a hero's is 0, 1, 3, 6 or 7), not \"{w}\"")),
        },
        "players" => Ok(Test::Players { op: op(c)?, n: c.number("the number of players")? }),
        // Part 88: a kept best, against a number or the value now.
        "best" => {
            let name = value_name(c)?;
            if c.peek_bare() == Some("beaten") {
                c.at += 1;
                return Ok(Test::Best { name, than: None });
            }
            Ok(Test::Best { name, than: Some((op(c)?, c.number("the number")?)) })
        }
        // Part 89: how many copies stand, of a piece or of all.
        "spawned" => {
            let id = if c.peek_bare() == Some("all") {
                c.at += 1;
                None
            } else {
                Some(c.number("the piece's id (or all)")?)
            };
            Ok(Test::Spawned { id, op: op(c)?, n: c.number("the number")? })
        }
        // Part 90: how many times the hero's blows have hit a piece.
        "hits" => Ok(Test::Hits { id: c.number("the piece's id")?, op: op(c)?, n: c.number("the number")? }),
        w => Err(format!("\"{w}\" isn't a test (flag, value, item, money, quest, alive, hp, near, hero, chance, time, movie, clock, score, mote, dig, switch, gate, facing, petpet or players)")),
    }
}

/// A Mote word's name if one comes next (armour, shield or weapon), else the weapon word (2).
fn read_mote_word(c: &mut Cursor) -> u8 {
    match c.peek_bare().and_then(|w| MOTE_WORDS.iter().position(|m| *m == w)) {
        Some(k) => {
            c.at += 1;
            k as u8
        }
        None => 2,
    }
}

/// A Mote's id (160 to 173).
fn read_mote(c: &mut Cursor) -> Result<u32, String> {
    let id: u32 = c.number("the Mote (160 to 173)")?;
    if is_mote(id) { Ok(id) } else { Err(format!("{id} isn't a Mote: the Motes are items {} to {}", MOTES.0, MOTES.1)) }
}

/// A character's id, or `hero` (None).
fn read_who(c: &mut Cursor, what: &str) -> Result<Option<u32>, String> {
    if c.peek_bare() == Some("hero") {
        c.at += 1;
        Ok(None)
    } else {
        c.number(what).map(Some)
    }
}

/// The words a spawn of a copy may have after its piece (part 89).
const SPAWN_WORDS: [&str; 9] = ["at", "for", "as", "fall", "bounce", "follow", "chase", "flee", "speed"];

/// A spawn of a copy after its piece's id (part 89): `[at X Y Z|at THING|at hero] [for SECONDS] [as LIST]
/// [fall|bounce|chase|flee|follow WAY ...] [speed SPEED]`, in any order.
fn read_spawn_copy(c: &mut Cursor, id: u32) -> Result<SpawnCopy, String> {
    let mut s = SpawnCopy { id, at: None, seconds: None, list: None, moves: None };
    let mut speed = None;
    while let Some(w) = c.peek_bare().filter(|w| SPAWN_WORDS.contains(w)).map(str::to_string) {
        c.at += 1;
        let once = |had: bool| if had { Err(format!("a spawn has one {w}")) } else { Ok(()) };
        match w.as_str() {
            "at" => {
                once(s.at.is_some())?;
                s.at = Some(if c.peek_bare() == Some("hero") {
                    c.at += 1;
                    SpawnAt::Hero
                } else {
                    let first = c.bare("a place (X Y Z), a piece's id or hero")?;
                    if next_number(c) {
                        let x: f32 = first.parse().map_err(|_| format!("a place's X should be a number, not \"{first}\""))?;
                        let (y, z) = (c.float("a place's Y")?, c.float("a place's Z")?);
                        if !x.is_finite() {
                            return Err("a place's X isn't a usable number".into());
                        }
                        SpawnAt::Place([x, y, z])
                    } else {
                        SpawnAt::Piece(first.parse().map_err(|_| format!("at takes X Y Z, a piece's id or hero, not \"{first}\""))?)
                    }
                });
            }
            "for" => {
                once(s.seconds.is_some())?;
                let t = c.float("its seconds")?;
                if !(SPAWN_SECONDS.0..=SPAWN_SECONDS.1).contains(&t) {
                    return Err(format!("a spawned thing lasts {} to {} seconds", SPAWN_SECONDS.0, SPAWN_SECONDS.1));
                }
                s.seconds = Some(t);
            }
            "as" => {
                once(s.list.is_some())?;
                s.list = Some(c.number("the list's id")?);
            }
            "speed" => {
                once(speed.is_some())?;
                let v = c.float("its speed")?;
                if !(MOVE_SPEEDS.0..=MOVE_SPEEDS.1).contains(&v) {
                    return Err(format!("a mover's speed is {} to {} units a second", MOVE_SPEEDS.0, MOVE_SPEEDS.1));
                }
                speed = Some(v);
            }
            rule => {
                if s.moves.is_some() {
                    return Err("a spawn has one mover (fall, bounce, follow, chase or flee)".into());
                }
                let rule = match rule {
                    "fall" => MoveRule::Fall,
                    "bounce" => MoveRule::Bounce,
                    "chase" => MoveRule::Chase,
                    "flee" => MoveRule::Flee,
                    _ => {
                        let mut way = Vec::new();
                        while next_whole(c) {
                            way.push(c.number("a path's or point's id")?);
                        }
                        if way.is_empty() || way.len() > PATH_POINTS {
                            return Err(format!("follow names a path, or 1 to {PATH_POINTS} points"));
                        }
                        MoveRule::Follow(way)
                    }
                };
                s.moves = Some(Moves { speed: rule.speed(), rule });
            }
        }
    }
    match (&mut s.moves, speed) {
        (Some(m), Some(v)) => m.speed = v,
        (None, Some(_)) => return Err("speed goes with a mover: fall, bounce, follow, chase or flee".into()),
        _ => {}
    }
    Ok(s)
}

/// A spawn of a copy's words after `spawn ID` (part 89), as its line writes them.
pub fn spawn_copy_words(s: &SpawnCopy) -> String {
    let mut out = String::new();
    match s.at {
        Some(SpawnAt::Place([x, y, z])) => {
            let _ = write!(out, " at {x} {y} {z}");
        }
        Some(SpawnAt::Piece(p)) => {
            let _ = write!(out, " at {p}");
        }
        Some(SpawnAt::Hero) => out.push_str(" at hero"),
        None => {}
    }
    if let Some(t) = s.seconds {
        let _ = write!(out, " for {t}");
    }
    if let Some(l) = s.list {
        let _ = write!(out, " as {l}");
    }
    if let Some(m) = &s.moves {
        let _ = write!(out, " {}", m.rule.word());
        if let MoveRule::Follow(way) = &m.rule {
            for p in way {
                let _ = write!(out, " {p}");
            }
        }
        if m.speed != m.rule.speed() {
            let _ = write!(out, " speed {}", m.speed);
        }
    }
    out
}

fn read_action(c: &mut Cursor) -> Result<Action, String> {
    let w = c.bare("an action")?;
    if !has_form(ACTION_FORMS, &w) {
        return Err(format!("\"{w}\" isn't an action ({})", form_words(ACTION_FORMS)));
    }
    match w.as_str() {
        "warp" => Ok(Action::Warp { pack: c.number("the pack")?, entry: c.number("the entry")? }),
        "go" => Ok(Action::Go { pack: c.number("the pack")?, point: c.number("the point")? }),
        // Part 51: the trip with the game's fades, and the credits roll.
        "exit" => Ok(Action::Exit { pack: c.number("the pack")?, point: c.number("the point")? }),
        "credits" => Ok(Action::Credits),
        // Part 59: the land's own door.
        "landdoor" => Ok(Action::LandDoor { door: c.number("the land's door")? }),
        "home" => {
            let who = c.number("the character's id")?;
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Home { who, wait })
        }
        "text" => Ok(Action::Text(c.quoted("the text")?)),
        "say" => Ok(Action::Say { who: c.quoted("the speaker")?, text: c.quoted("the text")? }),
        "show" => Ok(Action::Show(c.number("the id")?)),
        "hide" => Ok(Action::Hide(c.number("the id")?)),
        "flag" => Ok(Action::Flag { flag: c.number("the flag number")?, on: c.on_off()? }),
        "set" => Ok(Action::Set { name: value_name(c)?, n: c.number("the number")? }),
        "add" => Ok(Action::Add { name: value_name(c)?, n: c.number("the number")? }),
        "give" => Ok(Action::Give { item: c.number("the item")?, n: c.number("how many")? }),
        "take" => Ok(Action::Take { item: c.number("the item")?, n: c.number("how many")? }),
        "money" => Ok(Action::Money(c.number("the Neopoints")?)),
        "heal" => {
            if !next_whole(c) {
                return Ok(Action::Heal);
            }
            let n: u32 = c.number("the health")?;
            if n == 0 { Err("heal N gives 1 or more health (heal alone fills it)".into()) } else { Ok(Action::HealBy(n)) }
        }
        "hurt" => {
            let n: u32 = c.number("the damage")?;
            if n > HAZARD_HURT_MOST {
                return Err(format!("hurt takes 0 to {HAZARD_HURT_MOST} HP"));
            }
            let (mut knock, mut from) = (0.0, None);
            loop {
                match c.peek_bare() {
                    Some("knock") => {
                        c.at += 1;
                        knock = c.float("the push")?;
                        if !(HAZARD_KNOCKS.0..=HAZARD_KNOCKS.1).contains(&knock) {
                            return Err(format!("a push is {} to {}", HAZARD_KNOCKS.0, HAZARD_KNOCKS.1));
                        }
                    }
                    Some("from") => {
                        c.at += 1;
                        from = Some(c.number("the id it pushes from")?);
                    }
                    _ => break,
                }
            }
            Ok(Action::Hurt { n, knock, from })
        }
        "status" => {
            let (code, seconds) = read_status(c)?;
            Ok(Action::Status { code, seconds })
        }
        "switch" => {
            let w = c.bare("tor or roberta")?;
            let hero = SWAP_WORDS[..2].iter().position(|h| *h == w).ok_or_else(|| format!("the hero is tor or roberta, not \"{w}\""))? as u32;
            let (mut effects, mut fade) = (false, false);
            loop {
                match c.peek_bare() {
                    Some("effects") => effects = true,
                    Some("fade") => fade = true,
                    _ => break,
                }
                c.at += 1;
            }
            Ok(Action::Switch { hero, effects, fade })
        }
        "swap" => {
            let w = c.bare("tor, roberta, free or locked")?;
            let m = SWAP_WORDS.iter().position(|h| *h == w).ok_or_else(|| format!("a swap mode is tor, roberta, free or locked, not \"{w}\""))?;
            Ok(Action::Swap(m as u32))
        }
        "equip" => {
            let mote = if c.peek_bare() == Some("none") {
                c.at += 1;
                None
            } else {
                Some(read_mote(c)?)
            };
            let word = read_mote_word(c);
            let hero = match c.peek_bare() {
                Some("tor") => Some(0),
                Some("roberta") => Some(1),
                _ => None,
            };
            if hero.is_some() {
                c.at += 1;
            }
            Ok(Action::Equip { mote, word, hero })
        }
        "charge" => {
            let (mote, word) = match c.peek_bare().and_then(|w| MOTE_WORDS.iter().position(|m| *m == w)) {
                Some(k) => {
                    c.at += 1;
                    (None, k as u8)
                }
                None => (Some(read_mote(c)?), 2),
            };
            let n: i32 = c.number("the charge (below 0 uses it)")?;
            if n == 0 || n.abs() > CHARGE_MOST {
                return Err(format!("a charge adds 1 to {CHARGE_MOST}, or uses it (-1 to -{CHARGE_MOST})"));
            }
            Ok(Action::Charge { mote, word, n })
        }
        "kill" => Ok(Action::Kill),
        "control" => Ok(Action::Control(c.on_off()?)),
        "checkpoint" => Ok(Action::Checkpoint(c.number("the point")?)),
        "drop" => Ok(Action::Drop(c.number("the point")?)),
        "hazard" => {
            let id = c.number("the hazard's id")?;
            let on = if c.peek_bare() == Some("off") {
                c.at += 1;
                false
            } else {
                true
            };
            Ok(Action::Hazard { id, on })
        }
        "effect" => {
            let id = c.number("the effect's id")?;
            let on = match c.bare("start or stop")?.as_str() {
                "start" => true,
                "stop" => false,
                w => return Err(format!("an effect action is effect ID start or effect ID stop, not \"{w}\"")),
            };
            Ok(Action::Effect { id, on })
        }
        "clock" => {
            let d = match c.bare("up, down, stop, go or off")?.as_str() {
                "up" => match c.peek_bare().map(str::parse::<u32>) {
                    Some(Ok(_)) => ClockDo::Up(Some(read_limit(c)?)),
                    _ => ClockDo::Up(None),
                },
                "down" => ClockDo::Down(read_limit(c)?),
                "stop" => ClockDo::Stop,
                "go" => ClockDo::Go,
                "off" => ClockDo::Off,
                "colour" | "color" => ClockDo::Colour([c.number("the red (0 to 255)")?, c.number("the green (0 to 255)")?, c.number("the blue (0 to 255)")?]),
                w => return Err(format!("a clock action is clock up [S], clock down S, clock stop, clock go, clock colour R G B or clock off, not \"{w}\"")),
            };
            Ok(Action::Clock(d))
        }
        "game" => {
            let id = c.number("the game's id")?;
            let on = match c.bare("start or stop")?.as_str() {
                "start" => true,
                "stop" => false,
                w => return Err(format!("a game action is game ID start or game ID stop, not \"{w}\"")),
            };
            Ok(Action::Game { id, on })
        }
        // Part 87: a mode piece on or off.
        "mode" => {
            let id = c.number("the mode's id")?;
            let on = match c.bare("on, off, win or lose")?.as_str() {
                "on" => true,
                "off" => false,
                // Part 91: the mode ends won or lost, with its end screen.
                "win" => return Ok(Action::Finish { id, won: true }),
                "lose" => return Ok(Action::Finish { id, won: false }),
                w => return Err(format!("a mode action is mode ID on, off, win or lose, not \"{w}\"")),
            };
            Ok(Action::Mode { id, on })
        }
        // Part 50: the monster bar on a character, the user's words on the screen, words in a button-prompt slot.
        "bar" => {
            if c.peek_bare() == Some("off") {
                c.at += 1;
                return Ok(Action::Bar { id: None, name: None });
            }
            let id = c.number("the added character's id")?;
            let name = match c.peek() {
                Some(Word::Quoted(_)) => Some(c.quoted("the name")?),
                _ => None,
            };
            Ok(Action::Bar { id: Some(id), name })
        }
        "message" => {
            if c.peek_bare() == Some("off") {
                c.at += 1;
                return Ok(Action::Message { text: None, seconds: 0.0 });
            }
            let text = c.quoted("the words")?;
            let seconds = if next_number(c) { c.float("the seconds")? } else { MESSAGE_SECONDS };
            if !(MESSAGE_SECONDS_RANGE.0..=MESSAGE_SECONDS_RANGE.1).contains(&seconds) {
                return Err(format!("a message shows for {} to {} seconds", MESSAGE_SECONDS_RANGE.0, MESSAGE_SECONDS_RANGE.1));
            }
            Ok(Action::Message { text: Some(text), seconds })
        }
        "prompt" => {
            let w = c.bare("the button (l1, l2, r1, r2, square or cross)")?;
            let Some(button) = PROMPT_BUTTONS.iter().position(|b| *b == w) else {
                return Err(format!("a prompt's button is l1, l2, r1, r2, square or cross, not \"{w}\""));
            };
            if c.peek_bare() == Some("off") {
                c.at += 1;
                return Ok(Action::Prompt { button: button as u8, text: None, seconds: None });
            }
            let text = prompt_words(c)?;
            let seconds = if next_number(c) {
                let s = c.float("the seconds")?;
                if !(PROMPT_SECONDS_RANGE.0..=PROMPT_SECONDS_RANGE.1).contains(&s) {
                    return Err(format!("a prompt shows for {} to {} seconds (none: until it is taken off)", PROMPT_SECONDS_RANGE.0, PROMPT_SECONDS_RANGE.1));
                }
                Some(s)
            } else {
                None
            };
            Ok(Action::Prompt { button: button as u8, text: Some(text), seconds })
        }
        // Part 45: an added model's own clip, or a disc world's placed object's; a mover.
        "animate" => {
            let object = c.peek_bare() == Some("object");
            if object {
                c.at += 1;
            }
            let id = c.number(if object { "the placed object's number" } else { "the added model's id" })?;
            let speed = |c: &mut Cursor| -> Result<f32, String> {
                if !matches!(c.peek_bare().map(str::parse::<f32>), Some(Ok(_))) {
                    return Ok(1.0);
                }
                let s = c.float("the speed")?;
                if s == 0.0 || s.abs() > ANIM_SPEED_MOST {
                    return Err(format!("an animation's speed is not 0, and at most {ANIM_SPEED_MOST} either way (1 its own pace)"));
                }
                Ok(s)
            };
            let how = match c.bare("play, loop, time, stop, first or last")?.as_str() {
                "play" => AnimDo::Play(speed(c)?),
                "loop" => AnimDo::Loop(speed(c)?),
                "time" => {
                    let t = c.float("the seconds")?;
                    if !(0.0..=600.0).contains(&t) {
                        return Err("an animation's time is 0 to 600 seconds".into());
                    }
                    AnimDo::Time(t)
                }
                "stop" => AnimDo::Stop,
                "first" => AnimDo::First,
                "last" => AnimDo::Last,
                w => return Err(format!("an animate action plays, loops, sets the time of, stops, or puts first or last the clip, not \"{w}\"")),
            };
            let wait = matches!(how, AnimDo::Play(_)) && c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Animate { id, object, how, wait })
        }
        "mover" => {
            let id = c.number("the mover's id")?;
            let go = match c.bare("start, stop or back")?.as_str() {
                "start" => MoverDo::Start,
                "stop" => MoverDo::Stop,
                "back" => MoverDo::Back,
                w => return Err(format!("a mover action is mover ID start, mover ID stop or mover ID back, not \"{w}\"")),
            };
            let wait = go != MoverDo::Stop && c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Mover { id, go, wait })
        }
        "map" => {
            let first = c.number("the dig site's id (or a world and its dig site's id)")?;
            match c.peek_bare().map(str::parse::<u32>) {
                Some(Ok(_)) => Ok(Action::Map { world: Some(first), dig: c.number("the dig site's id")? }),
                _ => Ok(Action::Map { world: None, dig: first }),
            }
        }
        "block" => {
            let id = c.number("the block's id")?;
            let go = match c.bare("home, to, off or on")?.as_str() {
                "home" => BlockDo::Home,
                "to" => BlockDo::To(c.number("the point's id")?),
                "off" => BlockDo::Off,
                "on" => BlockDo::On,
                w => return Err(format!("a block action is block ID home, block ID to POINT, block ID off or block ID on, not \"{w}\"")),
            };
            Ok(Action::Block { id, go })
        }
        "gate" => {
            let id = c.number("the gate's id")?;
            let go = match c.bare("open, shut or toggle")?.as_str() {
                "open" => GateDo::Open,
                "shut" => GateDo::Shut,
                "toggle" => GateDo::Toggle,
                w => return Err(format!("a gate action is gate ID open, gate ID shut or gate ID toggle, not \"{w}\"")),
            };
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Gate { id, go, wait })
        }
        "flip" => {
            let id = c.number("the plate's or hit switch's id")?;
            let on = match c.peek_bare() {
                Some("on") => Some(true),
                Some("off") => Some(false),
                _ => None,
            };
            if matches!(c.peek_bare(), Some("on" | "off" | "toggle")) {
                c.at += 1;
            }
            Ok(Action::Flip { id, on })
        }
        "turn" => {
            let id = c.number("the statue's id")?;
            let (to, degrees) = match c.peek_bare() {
                Some("to") => {
                    c.at += 1;
                    (true, Some(c.float("the degrees")?))
                }
                Some("by") => {
                    c.at += 1;
                    (false, Some(c.float("the degrees")?))
                }
                _ => (false, None),
            };
            if degrees.is_some_and(|d| d.abs() > 3600.0) {
                return Err("a statue turns -3600 to 3600 degrees".into());
            }
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Turn { id, to, degrees, wait })
        }
        "react" => {
            let id = c.number("the reaction's id")?;
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::React { id, wait })
        }
        "if" => {
            let mut tests = vec![read_test(c)?];
            while c.peek_bare() == Some("and") {
                c.at += 1;
                tests.push(read_test(c)?);
            }
            Ok(Action::If(tests))
        }
        "else" => Ok(Action::Else),
        "end" => Ok(Action::End),
        "repeat" => {
            let n: u32 = c.number("how many times")?;
            if !(1..=REPEAT_MOST).contains(&n) {
                return Err(format!("a repeat runs 1 to {REPEAT_MOST} times"));
            }
            Ok(Action::Repeat(n))
        }
        "meanwhile" => Ok(Action::Meanwhile),
        // Part 88: random numbers and choices, lists' picks and kept bests.
        "random" => {
            let name = value_name(c)?;
            let lo: i32 = c.number("the least it may be")?;
            let hi: i32 = c.number("the most it may be")?;
            if lo > hi {
                return Err(format!("random takes the least first, then the most ({lo} is above {hi})"));
            }
            Ok(Action::Random { name, lo, hi })
        }
        "choose" => Ok(Action::Choose),
        "or" => Ok(Action::Or),
        "pick" => Ok(Action::Pick(c.number("the list's id")?)),
        "best" => Ok(Action::Best(value_name(c)?)),
        "save" => Ok(Action::Save),
        "quest" => Ok(Action::Quest { name: c.quoted("the quest's name")?, text: c.quoted("the step")? }),
        "done" => Ok(Action::Done(c.quoted("the quest's name")?)),
        "step" => {
            let name = c.quoted("the quest's name")?;
            let to = if c.peek_bare() == Some("next") {
                c.at += 1;
                None
            } else {
                let n: u32 = c.number("the step (or next)")?;
                if !(1..=QUEST_STEPS + 1).contains(&n) {
                    return Err(format!("a quest's steps are numbered 1 to {QUEST_STEPS}"));
                }
                Some(n)
            };
            Ok(Action::Step { name, to })
        }
        "wait" => {
            let t = c.float("the seconds")?;
            if (0.0..=600.0).contains(&t) { Ok(Action::Wait(t)) } else { Err("wait 0 to 600 seconds".into()) }
        }
        "line" => Ok(Action::Line { pack: c.number("the world")?, n: c.number("the line")? }),
        "camera" => {
            if c.peek_bare() == Some("off") {
                c.at += 1;
                return Ok(Action::CameraOff);
            }
            let id = c.number("the camera's id")?;
            let (look, at) = read_look(c)?;
            Ok(Action::Camera { id, look, at })
        }
        "glide" => {
            let id = c.number("the camera's id")?;
            let seconds = c.float("the seconds")?;
            if (0.1..=600.0).contains(&seconds) { Ok(Action::Glide { id, seconds }) } else { Err("glide 0.1 to 600 seconds".into()) }
        }
        "movie" => {
            let n: u32 = c.number("the movie")?;
            if n < MOVIES { Ok(Action::Movie(n)) } else { Err(format!("a movie is 0 to {}", MOVIES - 1)) }
        }
        "walk" => {
            let who = read_who(c, "who walks (a character's id or hero)")?;
            let point = c.number("the point")?;
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Walk { who, point, wait })
        }
        "place" => Ok(Action::Place { id: c.number("the character's id")?, point: c.number("the point")? }),
        "face" => Ok(Action::Face { who: read_who(c, "who turns (a character's id or hero)")?, at: read_who(c, "who to face (a character's id or hero)")? }),
        "sound" => {
            let cue = c.number("the sound")?;
            let at = if c.peek_bare().is_some_and(|w| w.parse::<u32>().is_ok()) { Some(c.number("the point")?) } else { None };
            let bank = read_bank(c)?;
            match c.peek_bare() {
                Some("loop") => {
                    c.at += 1;
                    Ok(Action::Loop { cue, at, bank, on: true })
                }
                Some("stop") => {
                    c.at += 1;
                    Ok(Action::Loop { cue, at, bank, on: false })
                }
                _ => Ok(Action::Sound { cue, at, bank }),
            }
        }
        "music" => {
            if c.peek_bare() == Some("back") {
                c.at += 1;
                return Ok(Action::Music(None));
            }
            Ok(Action::Music(Some(read_tune(c)?)))
        }
        "sting" => {
            let n: u32 = c.number("the stinger (0 to 18)")?;
            if n >= STINGS {
                return Err(format!("the game's stingers are 0 to {}", STINGS - 1));
            }
            Ok(Action::Sting(n))
        }
        "haze" => Ok(Action::Haze(read_haze(c)?)),
        "timer" => {
            let name = value_name(c)?;
            if c.peek_bare() == Some("off") {
                c.at += 1;
                return Ok(Action::Timer { name, seconds: None, repeat: false });
            }
            let seconds = c.float("the seconds")?;
            if !(0.1..=36_000.0).contains(&seconds) {
                return Err("a timer runs 0.1 to 36000 seconds".into());
            }
            let repeat = c.peek_bare() == Some("repeat");
            if repeat {
                c.at += 1;
            }
            Ok(Action::Timer { name, seconds: Some(seconds), repeat })
        }
        "counter" => {
            let name = value_name(c)?;
            if c.peek_bare() == Some("off") {
                c.at += 1;
                return Ok(Action::Counter { name, label: None, of: None, shown: Shown::List });
            }
            let label = c.quoted("the counter's label")?;
            let of = if c.peek_bare() == Some("of") {
                c.at += 1;
                Some(c.number("the number to reach")?)
            } else {
                None
            };
            // Part 88: the HUD's score or lives instead of the quest list's line.
            let shown = match c.peek_bare() {
                Some("score") => Shown::Score,
                Some("lives") => Shown::Lives,
                _ => Shown::List,
            };
            if shown != Shown::List {
                c.at += 1;
            }
            Ok(Action::Counter { name, label: Some(label), of, shown })
        }
        "anim" => {
            let who = if c.peek_bare() == Some("hero") {
                c.at += 1;
                None
            } else {
                Some(c.number("the character's id, or hero")?)
            };
            let w = c.bare("the animation's number or name, or stop")?;
            let anim = if w == "stop" {
                Clip::Stop
            } else if let Ok(n) = w.parse::<u32>() {
                Clip::Number(n)
            } else if anim_name_ok(&w) {
                Clip::Named(w)
            } else {
                return Err(format!("\"{w}\" isn't an animation's number or name"));
            };
            let looped = c.peek_bare() == Some("loop");
            if looped {
                c.at += 1;
            }
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            if matches!(anim, Clip::Number(a) if a >= 1000) {
                return Err("an animation's number is below 1000".into());
            }
            Ok(Action::Anim { who, anim, looped, wait })
        }
        "ride" => {
            let path = c.number("the path")?;
            let seconds = c.float("the seconds")?;
            if !(0.1..=600.0).contains(&seconds) {
                return Err("a ride takes 0.1 to 600 seconds".into());
            }
            let mut up = RIDE_UP;
            if c.peek_bare() == Some("up") {
                c.at += 1;
                up = c.float("the height above the path")?;
            }
            let (look, at) = read_look(c)?;
            Ok(Action::Ride { path, seconds, up, look, at })
        }
        "move" => {
            let id = c.number("the model's id")?;
            let point = c.number("the point")?;
            let seconds = if c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) { c.float("the seconds")? } else { 1.0 };
            if !(0.0..=600.0).contains(&seconds) {
                return Err("a move takes 0 to 600 seconds".into());
            }
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Move { id, point, seconds, wait })
        }
        "fight" => Ok(Action::Fight(c.number("the boss fight's id")?)),
        "break" => Ok(Action::Break(c.number("the breakable's id")?)),
        "spawn" => {
            let id = c.number("the spawner's or thing's id")?;
            // Part 89: a copy, with where, how long, its list or its mover after it.
            if c.peek_bare().is_some_and(|w| SPAWN_WORDS.contains(&w)) {
                return read_spawn_copy(c, id).map(Action::SpawnCopy);
            }
            let on = if c.peek_bare() == Some("off") {
                c.at += 1;
                false
            } else {
                true
            };
            Ok(Action::Spawn { id, on })
        }
        // Part 89: a copy, a piece's copies or every one taken away.
        "despawn" => {
            if c.peek_bare() == Some("all") {
                c.at += 1;
                return Ok(Action::Despawn(None));
            }
            Ok(Action::Despawn(Some(c.number("the copy's or piece's id (or all)")?)))
        }
        "shop" => {
            let id = c.number("the shop's id")?;
            let on = if c.peek_bare() == Some("off") {
                c.at += 1;
                false
            } else {
                true
            };
            Ok(Action::Shop { id, on })
        }
        "fade" => {
            let out = match c.bare("out or in")?.as_str() {
                "out" => true,
                "in" => false,
                w => return Err(format!("a fade goes out or in, not \"{w}\"")),
            };
            let seconds = if c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) { c.float("the seconds")? } else { FADE_DEFAULT };
            if !(FADE_SECONDS.0..=FADE_SECONDS.1).contains(&seconds) {
                return Err(format!("a fade takes {} to {} seconds", FADE_SECONDS.0, FADE_SECONDS.1));
            }
            let colour = match c.peek_bare() {
                Some("white") => {
                    c.at += 1;
                    [255; 3]
                }
                Some("black") => {
                    c.at += 1;
                    [0; 3]
                }
                Some("rgb") => {
                    c.at += 1;
                    let mut v = [0u8; 3];
                    for (k, what) in ["red", "green", "blue"].into_iter().enumerate() {
                        let n: u32 = c.number(what)?;
                        v[k] = u8::try_from(n).map_err(|_| format!("{what} is 0 to 255"))?;
                    }
                    v
                }
                _ => [0; 3],
            };
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Fade { out, seconds, colour, wait })
        }
        "letterbox" => {
            let on = c.on_off()?;
            let seconds = if c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) { c.float("the seconds")? } else { FADE_DEFAULT };
            if !(FADE_SECONDS.0..=FADE_SECONDS.1).contains(&seconds) {
                return Err(format!("the letterbox bars take {} to {} seconds", FADE_SECONDS.0, FADE_SECONDS.1));
            }
            let wait = c.peek_bare() == Some("wait");
            if wait {
                c.at += 1;
            }
            Ok(Action::Letterbox { on, seconds, wait })
        }
        "shake" => {
            let seconds = c.float("the seconds")?;
            if !(SHAKE_SECONDS.0..=SHAKE_SECONDS.1).contains(&seconds) {
                return Err(format!("a shake lasts {} to {} seconds", SHAKE_SECONDS.0, SHAKE_SECONDS.1));
            }
            let strength = if c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) { c.float("the strength")? } else { 1.0 };
            if !(SHAKE_STRENGTH.0..=SHAKE_STRENGTH.1).contains(&strength) {
                return Err(format!("a shake's strength is {} to {}", SHAKE_STRENGTH.0, SHAKE_STRENGTH.1));
            }
            Ok(Action::Shake { seconds, strength })
        }
        "track" => {
            let mut keys = vec![(0.0, c.number("the first camera")?)];
            while c.peek_bare().is_some_and(|w| w.parse::<f32>().is_ok()) {
                let seconds = c.float("the seconds to the next camera")?;
                if !(0.1..=600.0).contains(&seconds) {
                    return Err("a track's step takes 0.1 to 600 seconds".into());
                }
                keys.push((seconds, c.number("the next camera")?));
            }
            if keys.len() < 2 {
                return Err("a track goes through two cameras or more: track FIRST SECONDS NEXT ...".into());
            }
            let (look, at) = read_look(c)?;
            Ok(Action::Track { keys, look, at })
        }
        w => Err(format!("\"{w}\" isn't an action")),
    }
}

// ---- Shapes in the world (the sim's frame: +Y up, the hero's entry faces +Z) ----

use crate::contact::BoxShape;
use crate::hero::Vec3;

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: Vec3, k: f32) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// `v` turned by `angle` radians about the unit axis `k` (Rodrigues).
fn rotate(v: Vec3, k: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    add(add(mul(v, c), mul(cross(k, v), s)), mul(k, dot(k, v) * (1.0 - c)))
}

impl Place {
    /// The turned unit axes (x, y, z): yaw about +Y, then pitch about +X, then roll about +Z,
    /// applied roll first.
    pub fn axes(&self) -> [Vec3; 3] {
        let [y, p, r] = self.turn.map(f32::to_radians);
        let turn = |v: Vec3| -> Vec3 {
            // Roll about Z.
            let v = [v[0] * r.cos() - v[1] * r.sin(), v[0] * r.sin() + v[1] * r.cos(), v[2]];
            // Pitch about X.
            let v = [v[0], v[1] * p.cos() - v[2] * p.sin(), v[1] * p.sin() + v[2] * p.cos()];
            // Yaw about Y.
            [v[0] * y.cos() + v[2] * y.sin(), v[1], -v[0] * y.sin() + v[2] * y.cos()]
        };
        [turn([1.0, 0.0, 0.0]), turn([0.0, 1.0, 0.0]), turn([0.0, 0.0, 1.0])]
    }

    /// A point of the place's own frame (unscaled) in the world.
    pub fn point(&self, local: Vec3) -> Vec3 {
        let [x, y, z] = self.axes();
        add(self.at, add(mul(x, local[0]), add(mul(y, local[1]), mul(z, local[2]))))
    }

    /// A world point in the place's own frame (unscaled).
    pub fn local(&self, world: Vec3) -> Vec3 {
        let [x, y, z] = self.axes();
        let d = sub(world, self.at);
        [dot(d, x), dot(d, y), dot(d, z)]
    }

    /// The column-major 4x4 matrix (position, turn, then size), the layout of the world's
    /// placement matrices.
    pub fn matrix(&self) -> [f32; 16] {
        let [x, y, z] = self.axes();
        let [sx, sy, sz] = self.size;
        [
            x[0] * sx, x[1] * sx, x[2] * sx, 0.0,
            y[0] * sy, y[1] * sy, y[2] * sy, 0.0,
            z[0] * sz, z[1] * sz, z[2] * sz, 0.0,
            self.at[0], self.at[1], self.at[2], 1.0,
        ]
    }

    /// The place of a column-major matrix with no shear (a mirrored one keeps its mirror in a
    /// negative width).
    pub fn from_matrix(m: &[f32; 16]) -> Place {
        let col = |k: usize| -> Vec3 { [m[4 * k], m[4 * k + 1], m[4 * k + 2]] };
        let (mut cx, cy, cz) = (col(0), col(1), col(2));
        let (mut sx, sy, sz) = (length(cx), length(cy), length(cz));
        let det = cx[0] * (cy[1] * cz[2] - cy[2] * cz[1]) - cx[1] * (cy[0] * cz[2] - cy[2] * cz[0]) + cx[2] * (cy[0] * cz[1] - cy[1] * cz[0]);
        if det < 0.0 {
            sx = -sx;
            cx = mul(cx, -1.0);
        }
        let unit = |v: Vec3, s: f32| if s.abs() > 1e-12 { mul(v, 1.0 / s.abs()) } else { v };
        let (ex, ey, ez) = (unit(cx, sx), unit(cy, sy), unit(cz, sz));
        let pitch = (-ez[1]).clamp(-1.0, 1.0).asin();
        let (yaw, roll) = if pitch.cos().abs() > 1e-4 {
            (ez[0].atan2(ez[2]), ex[1].atan2(ey[1]))
        } else {
            // Looking straight up or down: put the turn in the yaw.
            ((-ex[2]).atan2(ex[0]), 0.0)
        };
        let deg = |v: f32| {
            let d = v.to_degrees();
            if d.abs() < 1e-4 { 0.0 } else { d }
        };
        Place { at: [m[12], m[13], m[14]], turn: [deg(yaw), deg(pitch), deg(roll)], size: [sx, sy, sz] }
    }
}

/// A ramp is walkable up to this slope (a box top counts as floor while its up axis is above
/// 0.9 upright: about 25.8 degrees).
pub const RAMP_LIMIT_DEGREES: f32 = 25.8;

impl Solid {
    /// The push boxes the hero meets (each a low corner, up axis V, side axes A and B and full
    /// extents along V, A and B). A box is one; a ramp is a slab whose top is the slope, as thick
    /// as the ramp is high so nothing is hollow, and a low block at the back under the slope's
    /// top end so the slab's leaning back face can't be walked under.
    pub fn boxes(&self) -> Vec<BoxShape> {
        let p = &self.place;
        let [x, y, z] = p.axes();
        let [w, h, d] = p.size;
        match self.shape {
            Shape::Cylinder => cylinder_boxes(p),
            // Steps are met as the ramp under them (the game's own stairs are a ramp, SPEC-0018 Pack 1056).
            Shape::Ramp | Shape::Steps => {
                let l = h.hypot(d);
                // Up the slope and its upper normal, in the place's frame.
                let (u_l, n_l) = ([0.0, h / l, d / l], [0.0, d / l, -h / l]);
                let world = |v: Vec3| add(mul(x, v[0]), add(mul(y, v[1]), mul(z, v[2])));
                let (u, n) = (world(u_l), world(n_l));
                let front = p.point([0.0, 0.0, -d / 2.0]);
                let slab = BoxShape { origin: sub(sub(front, mul(n, h)), mul(x, w / 2.0)), axes: [n, x, u], extents: [h, w, l] };
                let back = (0.5f32).min(d * 0.25);
                let block = BoxShape {
                    origin: p.point([-w / 2.0, 0.0, d / 2.0 - back]),
                    axes: [y, x, z],
                    extents: [h * (1.0 - back / d), w, back],
                };
                vec![slab, block]
            }
            _ => vec![BoxShape { origin: p.point([-w / 2.0, 0.0, -d / 2.0]), axes: [y, x, z], extents: [h, w, d] }],
        }
    }

    /// The highest walkable top of this solid straight above or below (x, z) at or under
    /// `ceiling`: its height and upward normal.
    pub fn top(&self, x: f32, z: f32, ceiling: f32) -> Option<(f32, Vec3)> {
        let mut best: Option<(f32, Vec3)> = None;
        for b in self.boxes() {
            let Some(hit) = box_top(&b, x, z) else { continue };
            if hit.0 <= ceiling + 1e-3 && best.is_none_or(|(h, _)| hit.0 > h) {
                best = Some(hit);
            }
        }
        // A cylinder's oval top, all of it (its boxes leave gaps in a long oval).
        if let Some(hit) = (self.shape == Shape::Cylinder).then(|| cylinder_cap(&self.place, x, z)).flatten() {
            if hit.0 <= ceiling + 1e-3 && best.is_none_or(|(h, _)| hit.0 > h) {
                best = Some(hit);
            }
        }
        best
    }
}

/// How many sides a cylinder solid's push boxes give it.
pub const CYLINDER_SIDES: usize = 24;

/// A box from its low corner, three unit axes and its sizes along them (none below 0) as a push box whose V axis is
/// whichever of the three is nearest upright, turned to point up: its top face is the one walked on.
fn upright_box(low: Vec3, axes: [Vec3; 3], extents: [f32; 3]) -> BoxShape {
    let k = (0..3).max_by(|&a, &b| axes[a][1].abs().total_cmp(&axes[b][1].abs())).unwrap_or(0);
    let (mut origin, mut v) = (low, axes[k]);
    if v[1] < 0.0 {
        origin = add(origin, mul(v, extents[k]));
        v = mul(v, -1.0);
    }
    let (a, b) = ((k + 1) % 3, (k + 2) % 3);
    BoxShape { origin, axes: [v, axes[a], axes[b]], extents: [extents[k], extents[a], extents[b]] }
}

/// A cylinder solid's push boxes: its oval as `CYLINDER_SIDES` straight sides between corners on it, one box for each
/// side reaching in from it to the middle, each the cylinder's height along its axis. In a long oval a box that would
/// reach out of the far side is made shallower, and a box over the oval's middle fills what they leave.
fn cylinder_boxes(p: &Place) -> Vec<BoxShape> {
    let [x, y, z] = p.axes();
    let [w, h, d] = p.size.map(f32::abs);
    let (a, b) = (w * 0.5, d * 0.5);
    let n = CYLINDER_SIDES;
    let corners: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let t = k as f32 / n as f32 * std::f32::consts::TAU;
            [a * t.cos(), b * t.sin()]
        })
        .collect();
    // Each side's outward normal in the oval's plane.
    let normals: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let (p0, p1) = (corners[k], corners[(k + 1) % n]);
            let mut m = [p1[1] - p0[1], p0[0] - p1[0]];
            if m[0] * (p0[0] + p1[0]) + m[1] * (p0[1] + p1[1]) < 0.0 {
                m = [-m[0], -m[1]];
            }
            let l = m[0].hypot(m[1]).max(1e-6);
            [m[0] / l, m[1] / l]
        })
        .collect();
    let inside = |q: [f32; 2]| (0..n).all(|j| (q[0] - corners[j][0]) * normals[j][0] + (q[1] - corners[j][1]) * normals[j][1] <= 1e-4);
    let world = |v: [f32; 2]| add(mul(x, v[0]), mul(z, v[1]));
    let mut out = Vec::with_capacity(n + 1);
    let mut shallow = false;
    for k in 0..n {
        let (p0, p1, m) = (corners[k], corners[(k + 1) % n], normals[k]);
        let len = (p1[0] - p0[0]).hypot(p1[1] - p0[1]);
        if len < 1e-5 {
            continue;
        }
        let t = [(p1[0] - p0[0]) / len, (p1[1] - p0[1]) / len];
        let mut depth = p0[0] * m[0] + p0[1] * m[1];
        for _ in 0..40 {
            let (i0, i1) = ([p0[0] - m[0] * depth, p0[1] - m[1] * depth], [p1[0] - m[0] * depth, p1[1] - m[1] * depth]);
            if inside(i0) && inside(i1) {
                break;
            }
            depth *= 0.9;
            shallow = true;
        }
        let low = [p0[0] - m[0] * depth, p0[1] - m[1] * depth];
        out.push(upright_box(add(p.at, world(low)), [y, world(m), world(t)], [h, depth, len]));
    }
    if shallow || (a - b).abs() > 1e-3 {
        let c = std::f32::consts::FRAC_1_SQRT_2;
        out.push(upright_box(add(p.at, world([-a * c, -b * c])), [y, x, z], [h, 2.0 * a * c, 2.0 * b * c]));
    }
    out
}

/// Where the vertical line through (x, z) meets a cylinder solid's top end (while that looks up): its height and
/// normal.
fn cylinder_cap(p: &Place, x: f32, z: f32) -> Option<(f32, Vec3)> {
    let up = p.axes()[1];
    if up[1] < 0.1 {
        return None;
    }
    let c = p.point([0.0, p.size[1], 0.0]);
    let y = c[1] - (up[0] * (x - c[0]) + up[2] * (z - c[2])) / up[1];
    let l = p.local([x, y, z]);
    let (a, b) = ((p.size[0] * 0.5).abs().max(1e-4), (p.size[2] * 0.5).abs().max(1e-4));
    ((l[0] / a).powi(2) + (l[2] / b).powi(2) <= 1.0).then_some((y, up))
}

/// How high each of a flight's steps rises, about (this build's own: a step to every 0.4 units of height).
pub const STEP_RISE: f32 = 0.4;

/// How many steps a flight `h` high has: one to about every `STEP_RISE`, 1 to 64.
pub fn stair_steps(h: f32) -> usize {
    ((h.abs() / STEP_RISE).round() as usize).clamp(1, 64)
}

/// The treads of a flight of steps `h` high and `d` deep in its own frame (rising along +z from its front edge at
/// z = -d/2): each tread's front and back z and its top. Each tread is centred where the ramp under the flight (what
/// the hero walks on) reaches its top, so the ramp is never more than half a step from the tread over it; the first
/// half tread is the floor and the last tread is half as deep.
pub fn stair_treads(h: f32, d: f32) -> Vec<(f32, f32, f32)> {
    let n = stair_steps(h);
    let run = d / n as f32;
    (1..=n).map(|k| (-d / 2.0 + (k as f32 - 0.5) * run, (-d / 2.0 + (k as f32 + 0.5) * run).min(d / 2.0), h * k as f32 / n as f32)).collect()
}

/// How steep a ramp or a flight `h` high and `d` deep is, in degrees.
pub fn slope_degrees(h: f32, d: f32) -> f32 {
    h.abs().atan2(d.abs()).to_degrees()
}

impl Hill {
    /// A rock's place: on the ground under its middle (the hills' and the terrain's, `Land`), turned by its yaw only.
    pub fn rock_place(&self, land: Land) -> Place {
        let [x, _, z] = self.place.at;
        Place { at: [x, land.height(x, z), z], turn: [self.place.turn[0], 0.0, 0.0], size: self.place.size.map(f32::abs) }
    }

    /// How far under its place a rock's sides reach: half a unit under the lowest ground under its footprint (its
    /// corners, its sides' middles and its middle), so no gap shows on a slope.
    pub fn rock_foot(&self, land: Land) -> f32 {
        let p = self.rock_place(land);
        let [w, _, d] = p.size;
        let mut low = p.at[1];
        for i in 0..3 {
            for j in 0..3 {
                let q = p.point([(i as f32 - 1.0) * w * 0.5, 0.0, (j as f32 - 1.0) * d * 0.5]);
                low = low.min(land.height(q[0], q[2]));
            }
        }
        low - p.at[1] - 0.5
    }

    /// A rock's blocks in its place's frame (`rock_place`), each by its low and high corners: a cliff is one block; a
    /// cave or a tunnel the rock either side of its opening and over it (and behind a cave's end); steps the stack of
    /// their treads. Their sides reach down to `foot`.
    pub fn rock_blocks(&self, foot: f32) -> Vec<([f32; 3], [f32; 3])> {
        let [w, h, d] = self.place.size.map(f32::abs);
        let (x, z) = (w * 0.5, d * 0.5);
        match self.shape.saturating_sub(ROCK_SHAPES) {
            0 => vec![([-x, foot, -z], [x, h, z])],
            1 | 2 => {
                let (o, oh, back) = self.opening();
                let mut v = vec![([-x, foot, -z], [-o * 0.5, h, z]), ([o * 0.5, foot, -z], [x, h, z]), ([-o * 0.5, oh, -z], [o * 0.5, h, z])];
                if back > 0.0 {
                    v.push(([-o * 0.5, foot, z - back], [o * 0.5, oh, z]));
                }
                v
            }
            _ => stair_treads(h, d).into_iter().map(|(z0, z1, top)| ([-x, foot, z0], [x, top, z1])).collect(),
        }
    }
}

/// The push boxes of a user's world's rocks (`Hill::is_rock`), met as the solids' are: their blocks; steps are met as
/// the ramp under them, as the solid steps are.
pub fn rock_boxes(land: Land) -> Vec<BoxShape> {
    let mut out = Vec::new();
    for r in land.hills.iter().filter(|h| h.is_rock()) {
        let p = r.rock_place(land);
        if r.shape == ROCK_SHAPES + 3 {
            out.extend(Solid { shape: Shape::Ramp, place: p, invisible: false }.boxes());
            continue;
        }
        let [x, y, z] = p.axes();
        for (lo, hi) in r.rock_blocks(r.rock_foot(land)) {
            out.push(BoxShape { origin: p.point(lo), axes: [y, x, z], extents: [hi[1] - lo[1], hi[0] - lo[0], hi[2] - lo[2]] });
        }
    }
    out
}

/// Where the vertical line through (x, z) meets a push box's top face, if it does and the face
/// looks up: (height, the face's normal).
pub fn box_top(b: &BoxShape, x: f32, z: f32) -> Option<(f32, Vec3)> {
    let [v, a, bb] = b.axes;
    if v[1] < 0.1 {
        return None;
    }
    let q = add(b.origin, mul(v, b.extents[0]));
    let y = q[1] - (v[0] * (x - q[0]) + v[2] * (z - q[2])) / v[1];
    let d = sub([x, y, z], b.origin);
    let (ea, eb) = (b.extents[1], b.extents[2]);
    let within = |t: f32, e: f32| if e >= 0.0 { (-1e-4..=e + 1e-4).contains(&t) } else { (e - 1e-4..=1e-4).contains(&t) };
    (within(dot(d, a), ea) && within(dot(d, bb), eb)).then_some((y, v))
}

/// The records a level's climbing pieces give the game's climbing code (docs/EDITOR-ROADMAP.md part 46), in the forms a
/// disc world's take: type-10 records for the ladders, climb walls and ceilings (SPEC-0006 Type 10: a unit normal n, U
/// and V with U x V = n, each a plane with its offset in the fourth lane; u from 0 to LU, v from 0 at the bottom to LV;
/// links 0 below, 1 beyond u = LU, 2 above, 3 beyond u = 0), frame records for the ledges (SPEC-0018 Climb and hang
/// data: the face, run and top planes through the start, the top plane H at the edge and 0 at the wall's bottom), line
/// cylinders for the grab lines and aim targets for the anchors. Each comes with its piece's id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClimbRecords {
    /// The type-10 records, the pieces in id order; links index this list.
    pub panels: Vec<(u32, crate::climb::Panel)>,
    /// The ledges' edges, each with the edges joined at its end (link 1, the next) and at its start (link 3), as
    /// indices into this list.
    pub edges: Vec<(u32, crate::ledge::Edge, Option<usize>, Option<usize>)>,
    pub lines: Vec<(u32, crate::grab::Line)>,
    pub anchors: Vec<(u32, Vec3)>,
}

/// How near two records' edges must lie to be joined (this build's: the pieces are placed by hand).
pub const CLIMB_JOIN: f32 = 0.06;

/// A type-10 record from its corner at u = 0, v = 0, its unit axes U and V and its lengths (unlinked).
fn type10(origin: Vec3, u: Vec3, v: Vec3, lu: f32, lv: f32, kind: i8) -> crate::climb::Panel {
    let plane = |a: Vec3| [a[0], a[1], a[2], -dot(a, origin)];
    crate::climb::Panel { normal: plane(cross(u, v)), u: plane(u), v: plane(v), lu, lv, kind, links: [None; 4] }
}

/// A type-10 record's corner at u = 0, v = 0.
fn type10_origin(p: &crate::climb::Panel) -> Vec3 {
    let (n, u, v) = ([p.normal[0], p.normal[1], p.normal[2]], [p.u[0], p.u[1], p.u[2]], [p.v[0], p.v[1], p.v[2]]);
    add(add(mul(n, -p.normal[3]), mul(u, -p.u[3])), mul(v, -p.v[3]))
}

/// Whether the edge from `b` along unit `bd` for `bl` lies on the edge from `a` along unit `ad` for `al`, overlapping it.
fn edges_meet(a: Vec3, ad: Vec3, al: f32, b: Vec3, bd: Vec3, bl: f32) -> bool {
    if dot(ad, bd) < 0.99 {
        return false;
    }
    let t = dot(sub(b, a), ad);
    let off = sub(sub(b, a), mul(ad, t));
    length(off) < CLIMB_JOIN && t < al - 0.1 && t + bl > 0.1
}

/// The records of a level's climbing pieces (see `ClimbRecords`).
pub fn climb_records(edits: &Edits) -> ClimbRecords {
    let mut out = ClimbRecords::default();
    let climbs: Vec<(u32, &Climb)> = edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Climb(c) = p { Some((id, c)) } else { None }).collect();
    let face = |c: &Climb, kind: i8| {
        let [x, y, _] = c.place.axes();
        let [w, h, d] = c.place.size;
        type10(c.place.point([-w * 0.5, 0.0, d * 0.5]), x, y, w, h, kind)
    };
    // The walls' faces, to leave out the top of a wall another stands on in its plane.
    let walls: Vec<crate::climb::Panel> = climbs.iter().filter(|(_, c)| c.kind == ClimbKind::Wall).map(|(_, c)| face(c, -2)).collect();
    for (id, c) in &climbs {
        let [x, y, z] = c.place.axes();
        let [w, h, d] = c.place.size;
        match c.kind {
            ClimbKind::Ladder | ClimbKind::Wall => {
                let kind = if c.kind == ClimbKind::Ladder { -3 } else { -2 };
                let f = face(c, kind);
                out.panels.push((*id, f));
                let top_corner = c.place.point([-w * 0.5, h, d * 0.5]);
                let covered = c.kind == ClimbKind::Wall
                    && walls.iter().any(|o| *o != f && dot(o.n(), f.n()) > 0.99 && edges_meet(top_corner, x, w, type10_origin(o), [o.u[0], o.u[1], o.u[2]], o.lu));
                if !covered {
                    out.panels.push((*id, type10(top_corner, x, mul(z, -1.0), w, d, kind)));
                }
            }
            ClimbKind::Ceiling => out.panels.push((*id, type10(c.place.point([-w * 0.5, 0.0, -d * 0.5]), x, z, w, d, -2))),
            ClimbKind::Ledge => {
                let start = c.place.point([-w * 0.5, h, d * 0.5]);
                let plane = |a: Vec3, at: f32| [a[0], a[1], a[2], at - dot(a, start)];
                let e = crate::ledge::Edge { start, face: plane(z, 0.0), run: plane(x, 0.0), top: plane(y, h), length: w, height: h, kind: 0 };
                out.edges.push((*id, e, None, None));
            }
            ClimbKind::Line => out.lines.push((*id, crate::grab::Line { a: c.place.at, u: z, length: c.place.size[2], radius: c.place.size[0] * 0.5, mask: 0 })),
            ClimbKind::Anchor => out.anchors.push((*id, c.place.at)),
        }
    }
    // The type-10 links, each kind with its own: a record whose u = LU edge is another's u = 0 edge is joined to it
    // beside (1 and 3), one whose top edge is another's bottom edge above (2 and 0); a neighbour in the same plane
    // first.
    let n = out.panels.len();
    let axis = |q: [f32; 4]| [q[0], q[1], q[2]];
    for pass in 0..2 {
        for i in 0..n {
            for j in 0..n {
                let (a, b) = (out.panels[i].1, out.panels[j].1);
                if i == j || a.kind != b.kind || (pass == 0 && dot(a.n(), b.n()) <= 0.99) {
                    continue;
                }
                let (oa, ob) = (type10_origin(&a), type10_origin(&b));
                if a.links[1].is_none() && b.links[3].is_none() && edges_meet(add(oa, mul(axis(a.u), a.lu)), axis(a.v), a.lv, ob, axis(b.v), b.lv) {
                    out.panels[i].1.links[1] = Some(j);
                    out.panels[j].1.links[3] = Some(i);
                }
                if a.links[2].is_none() && b.links[0].is_none() && edges_meet(add(oa, mul(axis(a.v), a.lv)), axis(a.u), a.lu, ob, axis(b.u), b.lu) {
                    out.panels[i].1.links[2] = Some(j);
                    out.panels[j].1.links[0] = Some(i);
                }
            }
        }
    }
    // The ledges joined end to start.
    let m = out.edges.len();
    for i in 0..m {
        let a = out.edges[i].1;
        let end = add(a.start, mul([a.run[0], a.run[1], a.run[2]], a.length));
        if let Some(j) = (0..m).find(|&j| j != i && out.edges[j].3.is_none() && length(sub(out.edges[j].1.start, end)) < CLIMB_JOIN) {
            out.edges[i].2 = Some(j);
            out.edges[j].3 = Some(i);
        }
    }
    out
}

/// How far under an event area's bottom a point still counts as in it: the area stands on the floor, and feet on
/// that floor are in it.
impl Path {
    /// Point `k` in the world (its place's frame, sized).
    pub fn world_point(&self, k: usize) -> Option<Vec3> {
        let q = self.points.get(k)?;
        let s = self.place.size;
        Some(self.place.point([q[0] * s[0], q[1] * s[1], q[2] * s[2]]))
    }

    /// The points in the world.
    pub fn world_points(&self) -> Vec<Vec3> {
        (0..self.points.len()).filter_map(|k| self.world_point(k)).collect()
    }

    /// A world position as one of the path's points (in its place's frame).
    pub fn local_point(&self, world: Vec3) -> Vec3 {
        let l = self.place.local(world);
        let s = self.place.size.map(|v| if v.abs() < 1e-6 { 1.0 } else { v });
        [l[0] / s[0], l[1] / s[1], l[2] / s[2]]
    }

    /// The smooth curve through the points (Catmull-Rom; an open path's ends are held straight), sampled about every
    /// `step` units along it, in the world. A closed path's last sample is its first.
    pub fn curve(&self, step: f32) -> Vec<Vec3> {
        let p = self.world_points();
        let n = p.len();
        if n < 2 {
            return p;
        }
        let step = step.max(0.05);
        let get = |i: isize| -> Vec3 {
            if self.closed {
                p[i.rem_euclid(n as isize) as usize]
            } else if i < 0 {
                // Past an end: the end mirrored, so the curve leaves it straight toward its neighbour.
                sub(mul(p[0], 2.0), p[1])
            } else if i as usize >= n {
                sub(mul(p[n - 1], 2.0), p[n - 2])
            } else {
                p[i as usize]
            }
        };
        let segments = if self.closed { n } else { n - 1 };
        let mut out = Vec::new();
        for i in 0..segments as isize {
            let (p0, p1, p2, p3) = (get(i - 1), get(i), get(i + 1), get(i + 2));
            let count = (length(sub(p2, p1)) / step).ceil().clamp(1.0, 2000.0) as usize;
            for j in 0..count {
                let t = j as f32 / count as f32;
                let (t2, t3) = (t * t, t * t * t);
                // 0.5 * (2 p1 + (p2 - p0) t + (2 p0 - 5 p1 + 4 p2 - p3) t^2 + (3 p1 - p0 - 3 p2 + p3) t^3)
                let q: Vec3 = std::array::from_fn(|k| 0.5 * (2.0 * p1[k] + (p2[k] - p0[k]) * t + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t2 + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * t3));
                out.push(q);
            }
        }
        out.push(if self.closed { p[0] } else { p[n - 1] });
        out
    }

    /// How far a point is from the curve across the ground (x and z), and the sample nearest it.
    pub fn distance(&self, x: f32, z: f32) -> Option<(f32, usize)> {
        let c = self.curve(0.5);
        let mut best: Option<(f32, usize)> = None;
        for (i, w) in c.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
            let len2 = dx * dx + dz * dz;
            let t = if len2 < 1e-9 { 0.0 } else { (((x - a[0]) * dx + (z - a[2]) * dz) / len2).clamp(0.0, 1.0) };
            let d = (a[0] + dx * t - x).hypot(a[2] + dz * t - z);
            if best.is_none_or(|(b, _)| d < b) {
                best = Some((d, if t < 0.5 { i } else { i + 1 }));
            }
        }
        best
    }
}

/// A walker on a path (`Added::walks`): the route's points and where it is on them. It starts at the point nearest
/// it and walks on to the end and back (a closed path: round and round).
#[derive(Clone, Debug, PartialEq)]
pub struct PathWalker {
    pub route: Vec<Vec3>,
    pub closed: bool,
    pub index: usize,
    pub forward: bool,
}

impl PathWalker {
    /// The route sampled from `path` (about 2 units apart), starting from the point nearest `from`.
    pub fn new(path: &Path, from: Vec3) -> Option<PathWalker> {
        let mut route = path.curve(2.0);
        if path.closed {
            route.pop();
        }
        if route.len() < 2 {
            return None;
        }
        let index = (0..route.len()).min_by(|&a, &b| {
            let d = |i: usize| (route[i][0] - from[0]).hypot(route[i][2] - from[2]);
            d(a).total_cmp(&d(b))
        })?;
        Some(PathWalker { route, closed: path.closed, index, forward: true })
    }

    /// The point walked to now.
    pub fn target(&self) -> Vec3 {
        self.route[self.index]
    }

    /// The next point, once the walker has reached this one.
    pub fn advance(&mut self) {
        let n = self.route.len();
        if self.closed {
            self.index = (self.index + 1) % n;
        } else if self.forward {
            if self.index + 1 < n {
                self.index += 1;
            } else {
                self.forward = false;
                self.index = n.saturating_sub(2);
            }
        } else if self.index > 0 {
            self.index -= 1;
        } else {
            self.forward = true;
            self.index = 1.min(n - 1);
        }
    }
}

pub const EVENT_FLOOR_SLACK: f32 = 0.25;

impl Event {
    /// Whether a point is inside the event's area (feet up to `EVENT_FLOOR_SLACK` under its bottom count).
    pub fn contains(&self, point: Vec3) -> bool {
        in_area(self.shape == Shape::Cylinder, &self.place, point)
    }
}

/// Whether a point is in a box or cylinder area standing on its place (feet up to `EVENT_FLOOR_SLACK` under its
/// bottom count): an event's area, a hazard's.
pub fn in_area(cylinder: bool, place: &Place, point: Vec3) -> bool {
    let [x, y, z] = place.local(point);
    let [w, h, d] = place.size;
    if !(-EVENT_FLOOR_SLACK..=h).contains(&y) {
        return false;
    }
    if cylinder {
        (x / (w / 2.0)).powi(2) + (z / (d / 2.0)).powi(2) <= 1.0
    } else {
        x.abs() <= w / 2.0 && z.abs() <= d / 2.0
    }
}

/// The most times a `repeat` block runs.
pub const REPEAT_MOST: u32 = 100;
/// The most actions a queue holds after a `repeat` copies its block out (the block runs fewer times then, once at
/// least).
pub const QUEUE_MOST: usize = 10_000;

/// An event's actions as they are queued (part 35): an `else` outside an `if` (or an `if`'s second one) and an
/// `end` with no block open are left out, and the blocks still open at the end are closed, so each block in the
/// queue ends in its own `end`.
pub fn closed(actions: &[Action]) -> Vec<Action> {
    let mut out = Vec::with_capacity(actions.len());
    // Each open block: whether it is an `if` (1) or a `choose` (2), and whether an `if`'s `else` has come.
    let mut open: Vec<(u8, bool)> = Vec::new();
    for a in actions {
        match a {
            Action::Else => match open.last_mut() {
                Some((1, other @ false)) => {
                    *other = true;
                    out.push(Action::Else);
                }
                _ => continue,
            },
            // Part 88: an `or` only in a `choose`.
            Action::Or => {
                if matches!(open.last(), Some((2, _))) {
                    out.push(Action::Or);
                }
            }
            Action::End => {
                if open.pop().is_some() {
                    out.push(Action::End);
                }
            }
            a => {
                if a.opens() {
                    open.push((if matches!(a, Action::If(_)) { 1 } else if *a == Action::Choose { 2 } else { 0 }, false));
                }
                out.push(a.clone());
            }
        }
    }
    out.extend(open.iter().map(|_| Action::End));
    out
}

/// The block whose opening word was just taken off the front of `queue`: where its own `else` is (an `if`'s) and
/// its `end`, as places in the queue, the blocks inside it passed over; no end, when it runs to the queue's end.
pub fn block_ends(queue: &std::collections::VecDeque<Action>) -> (Option<usize>, Option<usize>) {
    let mut depth = 0usize;
    let mut other = None;
    for (i, a) in queue.iter().enumerate() {
        match a {
            Action::Else if depth == 0 && other.is_none() => other = Some(i),
            Action::End if depth == 0 => return (other, Some(i)),
            Action::End => depth -= 1,
            a if a.opens() => depth += 1,
            _ => {}
        }
    }
    (other, None)
}

/// An `if` taken off the front of `queue`, whose tests hold (`holds`) or not: the branch that runs stays at the
/// front, and the other goes, with the `else` and the `end`.
pub fn branch(queue: &mut std::collections::VecDeque<Action>, holds: bool) {
    let (other, end) = block_ends(queue);
    let stop = end.map_or(queue.len(), |e| e + 1);
    match (holds, other) {
        (true, o) => {
            queue.drain(o.or(end).unwrap_or(queue.len())..stop);
        }
        (false, Some(o)) => {
            if let Some(e) = end {
                queue.remove(e);
            }
            queue.drain(..=o);
        }
        (false, None) => {
            queue.drain(..stop);
        }
    }
}

/// The block that a `meanwhile` or `repeat` just taken off the front of `queue` opens: taken out, with its `end`.
pub fn take_block(queue: &mut std::collections::VecDeque<Action>) -> std::collections::VecDeque<Action> {
    match block_ends(queue).1 {
        Some(e) => {
            let body = queue.drain(..e).collect();
            queue.pop_front();
            body
        }
        None => std::mem::take(queue),
    }
}

/// A `choose` taken off the front of `queue` (part 88): its block taken out and split at its own `or`s (those of the
/// blocks inside it passed over), and part `pick(parts)` of them (from 0) put at the front. The number of parts.
pub fn choose(queue: &mut std::collections::VecDeque<Action>, pick: impl FnOnce(usize) -> usize) -> usize {
    let body = take_block(queue);
    let mut parts: Vec<Vec<Action>> = vec![Vec::new()];
    let mut depth = 0usize;
    for a in body {
        match &a {
            Action::Or if depth == 0 => {
                parts.push(Vec::new());
                continue;
            }
            Action::End => depth = depth.saturating_sub(1),
            x if x.opens() => depth += 1,
            _ => {}
        }
        if let Some(last) = parts.last_mut() {
            last.push(a);
        }
    }
    let n = parts.len();
    let k = pick(n).min(n - 1);
    for a in parts.swap_remove(k).into_iter().rev() {
        queue.push_front(a);
    }
    n
}

/// A `repeat n` taken off the front of `queue`: its block put there `n` times over, then the rest (fewer times when
/// the queue would hold more than `QUEUE_MOST` actions, but once at least).
pub fn repeat(queue: &mut std::collections::VecDeque<Action>, n: u32) {
    let body = take_block(queue);
    if body.is_empty() {
        return;
    }
    let room = (QUEUE_MOST.saturating_sub(queue.len()) / body.len()).max(1);
    let times = (n as usize).min(room);
    let mut out: std::collections::VecDeque<Action> = body.iter().cycle().take(body.len() * times).cloned().collect();
    out.append(queue);
    *queue = out;
}

/// Something that happened in play that can set events off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Happening {
    Talk(u32),
    Town(String),
    Locked(u32),
    Pickup(u32),
    Defeat(u32),
    /// A timer ran out.
    Timer(String),
    /// An added breakable broke.
    Broken(u32),
    /// A spawner's wave (from 1) was all defeated.
    Cleared(u32, u32),
    /// An added item was bought, from that shop if one holds it.
    Bought { item: u32, shop: Option<u32> },
    /// The character an `enters` event names stands in its area now, by the event's id (looked at each tick).
    Inside(u32),
    /// The hero's attack, shot or Mote power met a `hit` event's area, by the event's id.
    Hit(u32),
    /// A minigame ended won, or lost (part 39).
    Won(u32),
    Lost(u32),
    /// The hero used an item (part 47): the game's use went through, or (`instead`) a `used ... instead` event took it.
    Used { item: u32, instead: bool },
    /// A dig site's dig is over (part 48).
    Dug(u32),
    /// The hero pressed Square in a `press` event's area, by the event's id (part 50).
    Press(u32),
    /// A puzzle piece changed (part 53; `Trigger::Switched`).
    Switched { id: u32, on: bool },
    /// A petpet of that kind joined the hero (part 54).
    Petpet(u8),
    /// A button (`BUTTONS`) was pressed this tick (part 87).
    Button(u8),
    /// A button is held down this tick (part 87; `button ... hold` counts the ticks).
    Held(u8),
    /// A mode piece is on this tick (part 87; `button ... mode`).
    ModeOn(u32),
    /// A value ran out: it went from above 0 to 0 or below (part 88; `Trigger::Out`).
    Out(String),
    /// A copy of that piece went because its time ran out (part 89; `Trigger::Gone`, by the piece copied).
    Gone(u32),
    /// A `touch` event's two sides came to touch (part 90), by the event's id.
    Touched(u32),
    /// A `hit PIECE` event's piece reached its count of hits (part 90), by the event's id.
    Struck(u32),
}

/// The events of one world in play. An area event runs when the hero walks in (not again until he has left and
/// comes back; areas he stands in when the world starts, or a warp puts him down in, don't run: he arrived there,
/// he didn't walk in); a talk, pickup or defeat event when that happens; an enter event on the world's first step;
/// a when event as its tests come true (on the first step too, if they hold then). Every event waits for its
/// tests (`ok`, which the caller also uses to leave out `once ever` events that have run), and a `once` event runs
/// only the first time each visit. An area event whose tests fail while the hero is inside runs as soon as they
/// hold.
///
/// In co-op (part 57; this build's own) every player's walk counts: an area event runs when any player walks into it
/// (each player is followed on their own: one already inside doesn't hold it off for another walking in), and a leave
/// event when any player walks out of it (`step_players`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventRun {
    inside: std::collections::BTreeSet<u32>,
    holding: std::collections::BTreeSet<u32>,
    ran: std::collections::BTreeSet<u32>,
    started: bool,
    /// The area and leave events each other player (2 to 4, in order) stands in, as `inside` is player 1's (part 57).
    others: Vec<std::collections::BTreeSet<u32>>,
    /// The ticks each `button ... hold` event's button has been held (part 87); `u32::MAX` once it has run, until the
    /// button is let go.
    held: std::collections::BTreeMap<u32, u32>,
}

impl EventRun {
    /// Whether event `id` has run in this visit and runs once a visit (it can't run again until the world is entered
    /// again).
    pub fn spent(&self, id: u32, e: &Event) -> bool {
        e.once == Once::Visit && self.ran.contains(&id)
    }

    /// One tick, for the hero's feet at `feet` and what happened since the last tick: the ids of the events to run
    /// now, in id order. `ok` says whether an event's tests hold (and that it may run).
    pub fn step<'a>(&mut self, events: impl IntoIterator<Item = (u32, &'a Event)>, feet: Vec3, happened: &[Happening], ok: impl Fn(u32, &Event) -> bool) -> Vec<u32> {
        self.step_players(events, &[feet], happened, ok).into_iter().map(|(id, _)| id).collect()
    }

    /// The set of area and leave events player `k` (0 player 1) stands in.
    fn inside_of(&mut self, k: usize) -> &mut std::collections::BTreeSet<u32> {
        match k {
            0 => &mut self.inside,
            k => &mut self.others[k - 1],
        }
    }

    /// One tick for every player in the world (part 57): `feet` holds player 1's feet first, then the other players'
    /// in order. Returns the events to run now, in id order, each with the player who set it off (0 player 1; for an
    /// event no walk sets off, 0). A player who has just come into the game counts as having arrived where it stands,
    /// as player 1 does on the first step: the areas it stands in don't run.
    pub fn step_players<'a>(&mut self, events: impl IntoIterator<Item = (u32, &'a Event)>, feet: &[Vec3], happened: &[Happening], ok: impl Fn(u32, &Event) -> bool) -> Vec<(u32, usize)> {
        let players = feet.len().max(1);
        let had = self.others.len();
        self.others.resize_with(players - 1, Default::default);
        let fresh = |k: usize| k > had;
        let mut out = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (id, e) in events {
            seen.insert(id);
            let spent = e.once == Once::Visit && self.ran.contains(&id);
            let mut by = 0;
            let go = match e.trigger {
                Trigger::Area => {
                    // The players who walked in this tick (from outside it).
                    let mut came = Vec::new();
                    for (k, &f) in feet.iter().enumerate() {
                        let started = self.started && !fresh(k);
                        let set = self.inside_of(k);
                        if !e.contains(f) {
                            set.remove(&id);
                        } else if !started {
                            set.insert(id);
                        } else if !set.contains(&id) {
                            came.push(k);
                        }
                    }
                    if came.is_empty() || spent || !ok(id, e) {
                        continue;
                    }
                    for &k in &came {
                        self.inside_of(k).insert(id);
                    }
                    by = came[0];
                    true
                }
                Trigger::Talk(t) => happened.contains(&Happening::Talk(t)) && !spent && ok(id, e),
                Trigger::Town(ref n) => happened.iter().any(|h| matches!(h, Happening::Town(m) if m == n)) && !spent && ok(id, e),
                Trigger::Locked(t) => happened.contains(&Happening::Locked(t)) && !spent && ok(id, e),
                Trigger::Pickup(t) => happened.contains(&Happening::Pickup(t)) && !spent && ok(id, e),
                Trigger::Defeat(t) => happened.contains(&Happening::Defeat(t)) && !spent && ok(id, e),
                Trigger::Timer(ref n) => happened.iter().any(|h| matches!(h, Happening::Timer(m) if m == n)) && !spent && ok(id, e),
                Trigger::Broken(t) => happened.contains(&Happening::Broken(t)) && !spent && ok(id, e),
                Trigger::Cleared { id: t, wave } => happened.iter().any(|h| matches!(h, Happening::Cleared(s, w) if *s == t && wave.is_none_or(|x| x == *w))) && !spent && ok(id, e),
                Trigger::Bought(t) => happened.iter().any(|h| matches!(h, Happening::Bought { item, shop } if t.is_none_or(|t| t == *item || Some(t) == *shop))) && !spent && ok(id, e),
                Trigger::Won(t) => happened.contains(&Happening::Won(t)) && !spent && ok(id, e),
                Trigger::Lost(t) => happened.contains(&Happening::Lost(t)) && !spent && ok(id, e),
                Trigger::Used { item: t, instead: i } => happened.iter().any(|h| matches!(h, Happening::Used { item, instead } if *instead == i && t.is_none_or(|t| t == *item))) && !spent && ok(id, e),
                Trigger::Dug(t) => happened.contains(&Happening::Dug(t)) && !spent && ok(id, e),
                Trigger::Press(_) => happened.contains(&Happening::Press(id)) && !spent && ok(id, e),
                Trigger::Switched { id: t, on } => happened.iter().any(|h| matches!(h, Happening::Switched { id: s, on: o } if *s == t && on.is_none_or(|w| w == *o))) && !spent && ok(id, e),
                Trigger::Petpet(t) => happened.iter().any(|h| matches!(h, Happening::Petpet(k) if t.is_none_or(|t| t == *k))) && !spent && ok(id, e),
                // Part 87: a press, or a hold that runs once when it has lasted its time (not again till it is let go);
                // a mode's buttons only while it is on (a hold starts again when it comes back on).
                Trigger::Button { button, hold_ms, mode } => {
                    let on = mode.is_none_or(|m| happened.contains(&Happening::ModeOn(m)));
                    match hold_ms {
                        None => on && happened.contains(&Happening::Button(button)) && !spent && ok(id, e),
                        Some(ms) => {
                            if !on || !happened.contains(&Happening::Held(button)) {
                                self.held.remove(&id);
                                continue;
                            }
                            let n = self.held.entry(id).or_insert(0);
                            if *n == u32::MAX {
                                continue;
                            }
                            *n += 1;
                            if *n >= hold_ticks(ms) && !spent && ok(id, e) {
                                *n = u32::MAX;
                                true
                            } else {
                                false
                            }
                        }
                    }
                }
                // Part 88: a value run out.
                Trigger::Out(ref n) => happened.iter().any(|h| matches!(h, Happening::Out(m) if m == n)) && !spent && ok(id, e),
                // Part 89: a copy's time run out.
                Trigger::Gone(t) => happened.contains(&Happening::Gone(t)) && !spent && ok(id, e),
                // Part 90: the game tells which touch and hit events their things met for (by the event's id).
                Trigger::Touch { .. } => happened.contains(&Happening::Touched(id)) && !spent && ok(id, e),
                Trigger::HitPiece { .. } => happened.contains(&Happening::Struck(id)) && !spent && ok(id, e),
                // Set off by the death hook (`died`), not here.
                Trigger::Died { .. } => false,
                // Run as he walks out of the area he was in (from the first step, or after he walked in); in co-op as any
                // player walks out of it.
                Trigger::Leave => {
                    let mut left = None;
                    for (k, &f) in feet.iter().enumerate() {
                        let set = self.inside_of(k);
                        if e.contains(f) {
                            set.insert(id);
                        } else if set.remove(&id) && left.is_none() {
                            left = Some(k);
                        }
                    }
                    match left {
                        Some(k) if !spent && ok(id, e) => {
                            by = k;
                            true
                        }
                        _ => false,
                    }
                }
                // As an area, for the character it names.
                Trigger::Enters(_) => {
                    if !happened.contains(&Happening::Inside(id)) {
                        self.inside.remove(&id);
                        continue;
                    }
                    if !self.started {
                        self.inside.insert(id);
                        continue;
                    }
                    if self.inside.contains(&id) || spent || !ok(id, e) {
                        continue;
                    }
                    self.inside.insert(id);
                    true
                }
                // Once a blow: not again until a tick with none on the area.
                Trigger::Hit => {
                    if !happened.contains(&Happening::Hit(id)) {
                        self.inside.remove(&id);
                        continue;
                    }
                    self.inside.insert(id) && !spent && ok(id, e)
                }
                Trigger::Enter => !self.started && !spent && ok(id, e),
                Trigger::When => {
                    if !ok(id, e) {
                        self.holding.remove(&id);
                        continue;
                    }
                    self.holding.insert(id) && !spent
                }
            };
            if go {
                self.ran.insert(id);
                out.push((id, by));
            }
        }
        self.inside.retain(|id| seen.contains(id));
        self.held.retain(|id, _| seen.contains(id));
        for set in &mut self.others {
            set.retain(|id| seen.contains(id));
        }
        self.holding.retain(|id| seen.contains(id));
        self.started = true;
        out
    }

    /// Another player (`k` from 1: player 2) put somewhere, as a warp puts the hero (part 57: brought back beside
    /// player 1, or through a door): the areas it stands in count as entered, so they don't run, and it didn't walk
    /// out of a leave area it was taken out of.
    pub fn arrived_player<'a>(&mut self, k: usize, events: impl IntoIterator<Item = (u32, &'a Event)>, feet: Vec3) {
        if k == 0 {
            return self.arrived(events, feet);
        }
        if self.others.len() < k {
            return;
        }
        let set = &mut self.others[k - 1];
        for (id, e) in events {
            match e.trigger {
                Trigger::Area | Trigger::Leave if e.contains(feet) => {
                    set.insert(id);
                }
                Trigger::Leave => {
                    set.remove(&id);
                }
                _ => {}
            }
        }
    }

    /// The hero put somewhere (a warp's arrival): the areas he stands in count as entered, so they don't run.
    pub fn arrived<'a>(&mut self, events: impl IntoIterator<Item = (u32, &'a Event)>, feet: Vec3) {
        for (id, e) in events {
            match e.trigger {
                Trigger::Area if e.contains(feet) => {
                    self.inside.insert(id);
                }
                // He didn't walk out of a leave area he was taken out of.
                Trigger::Leave => {
                    if e.contains(feet) {
                        self.inside.insert(id);
                    } else {
                        self.inside.remove(&id);
                    }
                }
                _ => {}
            }
        }
    }

    /// Whether the event has run this visit.
    pub fn has_run(&self, id: u32) -> bool {
        self.ran.contains(&id)
    }

    /// The hero died (part 34; SPEC-0055 section 5, as an area's death callback starts): the died events that start
    /// now (their tests hold, `ok`, and a `once` one hasn't run this visit), counted as run, and whether one spares
    /// him (its flag 1). `running`: the died events whose actions still run; while there are any none starts (a
    /// callback doesn't overlap its last run), but those running and those that would start still spare him.
    pub fn died<'a>(&mut self, events: impl IntoIterator<Item = (u32, &'a Event)>, running: &[u32], ok: impl Fn(u32, &Event) -> bool) -> (Vec<u32>, bool) {
        let mut ids = Vec::new();
        let mut spare = false;
        for (id, e) in events {
            let Trigger::Died { spare: s } = e.trigger else { continue };
            if running.contains(&id) {
                spare |= s;
                continue;
            }
            if self.spent(id, e) || !ok(id, e) {
                continue;
            }
            spare |= s;
            ids.push(id);
        }
        if !running.is_empty() {
            ids.clear();
        }
        self.ran.extend(ids.iter().copied());
        (ids, spare)
    }
}

/// A quest in the saved game.
#[derive(Clone, Debug, PartialEq)]
pub struct Quest {
    pub name: String,
    /// Its step's text, as the last `quest` action gave it (with `{value}`s still in it).
    pub text: String,
    pub done: bool,
    /// The step of a quest the level makes of steps (part 49; a `quest` line): 0 for a quest without steps, else its
    /// step's number, and once done one more than its last.
    pub step: u32,
}

/// What the events keep in a saved game: quest values, quests (in the order they were started) and the `once ever`
/// events that have run, as (world, id); and the user's world the hero was in, with his place and heading, since a
/// save names only the disc's worlds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub values: BTreeMap<String, i32>,
    pub quests: Vec<Quest>,
    pub ran: std::collections::BTreeSet<(u32, u32)>,
    pub world: Option<(u32, Vec3, f32)>,
    /// The `stays` characters defeated and the `stays` spawners cleared, as (world, id) (part 28).
    pub dead: std::collections::BTreeSet<(u32, u32)>,
    /// How many of each item with a stock have been bought, by (world, id) (part 30).
    pub sold: BTreeMap<(u32, u32), u32>,
    /// The deliveries started (1) and done (2), by (world, id) (part 39).
    pub games: BTreeMap<(u32, u32), i32>,
    /// Part 48: the dig sites whose maps are held, by (world, id) (dug ones are in `ran`); the added items picked up,
    /// which stay gone, by (world, id); and the once-per-area items (SPEC-0021 Stat-up items) gained in the user's
    /// worlds, by (world, item), since a save's once-per-area sets hold only the disc's worlds.
    pub maps: std::collections::BTreeSet<(u32, u32)>,
    pub taken: std::collections::BTreeSet<(u32, u32)>,
    pub stats: std::collections::BTreeSet<(u32, u32)>,
    /// A game the user's campaign began (part 51): its credits roll with the campaign's lines.
    pub campaign: bool,
    /// Part 88: the best kept for each value a `best NAME` action names, by world and name (this build's own).
    pub best: BTreeMap<(u32, String), i32>,
    /// Part 104: the door the hero came into one of the user's interiors by: its world, its piece and the side of it he
    /// stood on (1 its front, the way its turn faces; -1 its back). The interior's way out brings him back there.
    pub came_in: Option<(u32, u32, i8)>,
}

/// The first line of a progress file.
pub const PROGRESS_HEADER: &str = "neo-rs progress 1";

impl Progress {
    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.quests.is_empty() && self.ran.is_empty() && self.world.is_none() && self.dead.is_empty() && self.sold.is_empty() && self.games.is_empty() && self.maps.is_empty() && self.taken.is_empty() && self.stats.is_empty() && !self.campaign && self.best.is_empty() && self.came_in.is_none()
    }

    /// The best kept for value `name` in world `world` (part 88), if one is.
    pub fn best_of(&self, world: u32, name: &str) -> Option<i32> {
        self.best.get(&(world, name.to_string())).copied()
    }

    /// Value `n` kept as world `world`'s best for `name` when it is above the best kept, or none is kept yet (part 88):
    /// whether it was.
    pub fn keep_best(&mut self, world: u32, name: &str, n: i32) -> bool {
        match self.best_of(world, name) {
            Some(b) if b >= n => false,
            _ => {
                self.best.insert((world, name.to_string()), n);
                true
            }
        }
    }

    pub fn value(&self, name: &str) -> i32 {
        self.values.get(name).copied().unwrap_or(0)
    }

    pub fn quest(&self, name: &str) -> QuestIs {
        match self.quests.iter().find(|q| q.name == name) {
            None => QuestIs::New,
            Some(q) if q.done => QuestIs::Done,
            Some(_) => QuestIs::Active,
        }
    }

    /// A quest started, or its step changed (a done quest is started again). Returns whether it is new.
    pub fn set_quest(&mut self, name: &str, text: &str) -> bool {
        match self.quests.iter_mut().find(|q| q.name == name) {
            Some(q) => {
                q.text = text.to_string();
                q.done = false;
                false
            }
            None => {
                self.quests.push(Quest { name: name.to_string(), text: text.to_string(), done: false, step: 0 });
                true
            }
        }
    }

    /// A quest's step as a `step` test reads it: 0 when it isn't started.
    pub fn step(&self, name: &str) -> u32 {
        self.quests.iter().find(|q| q.name == name).map_or(0, |q| q.step)
    }

    /// A quest made of steps (part 49) put on step `step` (`done`: finished, its step one more than its last), its
    /// text emptied so the step's own shows. Returns whether it is new.
    pub fn set_step(&mut self, name: &str, step: u32, done: bool) -> bool {
        match self.quests.iter_mut().find(|q| q.name == name) {
            Some(q) => {
                (q.step, q.done) = (step, done);
                q.text.clear();
                false
            }
            None => {
                self.quests.push(Quest { name: name.to_string(), text: String::new(), done, step });
                true
            }
        }
    }

    /// A quest finished (one never started is added as done). Returns whether it wasn't done before.
    pub fn finish(&mut self, name: &str) -> bool {
        match self.quests.iter_mut().find(|q| q.name == name) {
            Some(q) => !std::mem::replace(&mut q.done, true),
            None => {
                self.quests.push(Quest { name: name.to_string(), text: String::new(), done: true, step: 0 });
                true
            }
        }
    }

    /// The lines of one game's progress (after a `slot` line, or alone).
    fn write_into(&self, s: &mut String) {
        for (name, n) in &self.values {
            let _ = writeln!(s, "value {name} {n}");
        }
        for q in &self.quests {
            let step = if q.step > 0 { format!(" step {}", q.step) } else { String::new() };
            let _ = writeln!(s, "quest {} {} {}{step}", quote(&q.name), if q.done { "done" } else { "active" }, quote(&q.text));
        }
        for (pack, id) in &self.ran {
            let _ = writeln!(s, "ran {pack} {id}");
        }
        for (pack, id) in &self.dead {
            let _ = writeln!(s, "dead {pack} {id}");
        }
        for ((pack, id), n) in &self.sold {
            let _ = writeln!(s, "sold {pack} {id} {n}");
        }
        for ((pack, id), n) in &self.games {
            let _ = writeln!(s, "game {pack} {id} {n}");
        }
        for (pack, id) in &self.maps {
            let _ = writeln!(s, "map {pack} {id}");
        }
        for (pack, id) in &self.taken {
            let _ = writeln!(s, "taken {pack} {id}");
        }
        for (pack, item) in &self.stats {
            let _ = writeln!(s, "stat {pack} {item}");
        }
        for ((pack, name), n) in &self.best {
            let _ = writeln!(s, "best {pack} {name} {n}");
        }
        if let Some((pack, at, yaw)) = self.world {
            let _ = writeln!(s, "world {pack} at {} {} {} turn {yaw}", at[0], at[1], at[2]);
        }
        if let Some((pack, door, side)) = self.came_in {
            let _ = writeln!(s, "camein {pack} {door} {}", if side < 0 { "back" } else { "front" });
        }
        if self.campaign {
            s.push_str("campaign\n");
        }
    }

    fn read_line(&mut self, c: &mut Cursor, keyword: &str) -> Result<(), String> {
        match keyword {
            "value" => {
                let name = value_name(c)?;
                let n = c.number("the number")?;
                self.values.insert(name, n);
            }
            "quest" => {
                let name = c.quoted("the quest's name")?;
                let done = match c.bare("active or done")?.as_str() {
                    "active" => false,
                    "done" => true,
                    w => return Err(format!("a saved quest is active or done, not \"{w}\"")),
                };
                let text = c.quoted("the step")?;
                let step = if c.peek_bare() == Some("step") {
                    c.at += 1;
                    c.number("the step's number")?
                } else {
                    0
                };
                self.quests.retain(|q| q.name != name);
                self.quests.push(Quest { name, text, done, step });
            }
            "ran" => {
                self.ran.insert((c.number("the world")?, c.number("the event")?));
            }
            "dead" => {
                self.dead.insert((c.number("the world")?, c.number("the character or spawner")?));
            }
            "sold" => {
                let key = (c.number("the world")?, c.number("the item")?);
                self.sold.insert(key, c.number("how many were bought")?);
            }
            "game" => {
                let key = (c.number("the world")?, c.number("the game")?);
                self.games.insert(key, c.number("the game's state")?);
            }
            "map" => {
                self.maps.insert((c.number("the world")?, c.number("the dig site")?));
            }
            "taken" => {
                self.taken.insert((c.number("the world")?, c.number("the item")?));
            }
            "stat" => {
                self.stats.insert((c.number("the world")?, c.number("the item")?));
            }
            "best" => {
                let key = (c.number("the world")?, value_name(c)?);
                self.best.insert(key, c.number("the best")?);
            }
            "world" => {
                let pack = c.number("the world")?;
                if c.bare("at")? != "at" {
                    return Err("expected \"at\"".into());
                }
                let at = c.three("a position")?;
                if c.bare("turn")? != "turn" {
                    return Err("expected \"turn\"".into());
                }
                self.world = Some((pack, at, c.float("the heading")?));
            }
            "camein" => {
                let (pack, door) = (c.number("the world")?, c.number("the door")?);
                let side = match c.bare("front or back")?.as_str() {
                    "front" => 1,
                    "back" => -1,
                    w => return Err(format!("a door's side is front or back, not \"{w}\"")),
                };
                self.came_in = Some((pack, door, side));
            }
            "campaign" => self.campaign = true,
            w => return Err(format!("unknown line \"{w}\"")),
        }
        c.end()
    }

    /// The progress of saved games, each under its save's key (play uses a hash of the saved slot), as text, in
    /// order.
    pub fn write_slots(slots: &[(u64, Progress)]) -> String {
        let mut s = String::new();
        s.push_str(PROGRESS_HEADER);
        s.push('\n');
        for (k, p) in slots.iter().filter(|(_, p)| !p.is_empty()) {
            let _ = writeln!(s, "slot {k}");
            p.write_into(&mut s);
        }
        s
    }

    /// Reads `write_slots`'s text; lines that can't be read are skipped and reported.
    pub fn parse_slots(text: &str) -> (Vec<(u64, Progress)>, Vec<LineError>) {
        let mut slots: Vec<(u64, Progress)> = Vec::new();
        let mut errors = Vec::new();
        let mut slot: Option<u64> = None;
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let t = raw.trim();
            if t.is_empty() || t.starts_with('#') || t == PROGRESS_HEADER {
                continue;
            }
            let result = (|| {
                let mut c = Cursor { words: words(t)?, at: 0 };
                let keyword = c.bare("a keyword")?;
                if keyword == "slot" {
                    let k = c.number("the slot")?;
                    c.end()?;
                    slots.retain(|(key, _)| *key != k);
                    slots.push((k, Progress::default()));
                    slot = Some(k);
                    return Ok(());
                }
                let Some(k) = slot else { return Err("a line before the first \"slot\"".into()) };
                let at = slots.iter().position(|(key, _)| *key == k).expect("its slot line made it");
                slots[at].1.read_line(&mut c, &keyword)
            })();
            if let Err(message) = result {
                errors.push(LineError { line, message });
            }
        }
        (slots, errors)
    }
}

/// A host's level files, as online play sends them to its joiners (part 57; this build's own): each world's level
/// file (its text) and land file (the terrain's heights, `Terrain::to_bytes`), by pack. A joiner plays these in place of
/// its own files while it is in the host's game, and writes none of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelFiles {
    pub files: BTreeMap<u32, (String, Option<Vec<u8>>)>,
}

/// The first bytes of `LevelFiles::to_bytes`.
pub const LEVEL_FILES_MAGIC: &[u8; 4] = b"NLF1";
/// The most worlds a bundle holds, and the most bytes it may be (a reader refuses more).
pub const LEVEL_FILES_MOST: usize = 4096;
pub const LEVEL_FILES_BYTES: usize = 64 << 20;

impl LevelFiles {
    /// The files as bytes: the magic, the count, then each world's pack, text and land (little-endian lengths; a land
    /// length of u32::MAX for none).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = LEVEL_FILES_MAGIC.to_vec();
        b.extend_from_slice(&(self.files.len() as u32).to_le_bytes());
        for (pack, (text, land)) in &self.files {
            b.extend_from_slice(&pack.to_le_bytes());
            b.extend_from_slice(&(text.len() as u32).to_le_bytes());
            b.extend_from_slice(text.as_bytes());
            match land {
                Some(l) => {
                    b.extend_from_slice(&(l.len() as u32).to_le_bytes());
                    b.extend_from_slice(l);
                }
                None => b.extend_from_slice(&u32::MAX.to_le_bytes()),
            }
        }
        b
    }

    /// Reads `to_bytes`'s bytes; anything short, too large, repeated or not text is refused.
    pub fn from_bytes(b: &[u8]) -> Result<Self, String> {
        if b.len() > LEVEL_FILES_BYTES {
            return Err(format!("{} bytes is more than a bundle may be", b.len()));
        }
        fn take_from<'a>(b: &'a [u8], at: &mut usize, n: usize) -> Result<&'a [u8], String> {
            let s = b.get(*at..at.checked_add(n).ok_or("too long")?).ok_or("the bundle ends early")?;
            *at += n;
            Ok(s)
        }
        let mut at = 0usize;
        let mut take = |n: usize| take_from(b, &mut at, n);
        if take(4)? != LEVEL_FILES_MAGIC {
            return Err("not a bundle of level files".into());
        }
        let u32_of = |s: &[u8]| u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
        let count = u32_of(take(4)?) as usize;
        if count > LEVEL_FILES_MOST {
            return Err(format!("{count} worlds is more than a bundle holds"));
        }
        let mut files = BTreeMap::new();
        for _ in 0..count {
            let pack = u32_of(take(4)?);
            let n = u32_of(take(4)?) as usize;
            let text = std::str::from_utf8(take(n)?).map_err(|_| format!("world {pack}'s level file isn't text"))?.to_string();
            let land = match u32_of(take(4)?) {
                u32::MAX => None,
                n => Some(take(n as usize)?.to_vec()),
            };
            if files.insert(pack, (text, land)).is_some() {
                return Err(format!("world {pack} is in the bundle twice"));
            }
        }
        if at != b.len() {
            return Err("bytes after the last world".into());
        }
        Ok(Self { files })
    }

    /// A hash of the bytes (FNV-1a, 64 bits): a joiner holds the host's files when its hash is the welcome's.
    pub fn hash_of(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
    }
}

/// Whether an action's result is part of the world every player sees, so that a joiner in the host's game applies it
/// when the host's events run it (part 57; this build's own): pieces shown, hidden, moved and animated, movers, the
/// level's effects, hazards and haze, and the quest values, quests, counters and the HUD clock. The rest reach the
/// joiner by the game's own sync (flags, items, Neopoints, talk boxes, cameras, fades, music, sounds, characters and
/// breakables) or are the host's alone (warps, the hero, the party).
pub fn joiner_applies(a: &Action) -> bool {
    matches!(
        a,
        Action::Show(_)
            | Action::Hide(_)
            | Action::Move { .. }
            | Action::Animate { object: false, .. }
            | Action::Mover { .. }
            | Action::Effect { .. }
            | Action::Hazard { .. }
            | Action::Haze(_)
            | Action::Set { .. }
            | Action::Add { .. }
            | Action::Quest { .. }
            | Action::Done(_)
            | Action::Counter { .. }
            | Action::Clock(_)
    )
}

/// An action as a joiner applies it (`joiner_applies`): at once, waiting for nothing (the host's actions after it are
/// sent when they run).
pub fn joiner_form(a: &Action) -> Action {
    let mut a = a.clone();
    match &mut a {
        Action::Move { wait, .. } | Action::Animate { wait, .. } | Action::Mover { wait, .. } => *wait = false,
        _ => {}
    }
    a
}

/// What an action a joiner applies (`joiner_applies`) stands for in the record a later joiner is sent (part 57): of
/// the actions with one key, the last leaves the world as it is (a piece shown or hidden, moved or animated, a
/// mover's way, an effect, a hazard, a counter, the clock, the haze). None for the quest values and quests, which go
/// with the progress.
pub fn joiner_key(a: &Action) -> Option<String> {
    Some(match a {
        Action::Show(id) | Action::Hide(id) => format!("show {id}"),
        Action::Move { id, .. } => format!("move {id}"),
        Action::Animate { id, .. } => format!("animate {id}"),
        Action::Mover { id, .. } => format!("mover {id}"),
        Action::Effect { id, .. } => format!("effect {id}"),
        Action::Hazard { id, .. } => format!("hazard {id}"),
        Action::Counter { name, .. } => format!("counter {name}"),
        Action::Clock(_) => "clock".into(),
        Action::Haze(_) => "haze".into(),
        _ => return None,
    })
}

/// Which players' doings set off an event of trigger `t` in co-op (part 57; this build's own): `true` for each
/// player's own (walking in or out, talking, a blow, an item used), `false` for what happens to the world everyone
/// shares (a pickup, a defeat, a timer, a wave, a game, a breakable, a dig, entering the world, tests coming true),
/// which any player's doing counts for once. A purchase, a locked chest's Square and the hero's death are player 1's
/// alone (only player 1 shops and opens the level's chests; another player's fall is co-op's knocked-out rule).
pub fn each_player(t: &Trigger) -> bool {
    matches!(t, Trigger::Area | Trigger::Leave | Trigger::Talk(_) | Trigger::Town(_) | Trigger::Hit | Trigger::Used { .. })
}

/// How far over the hero's feet a solid's top may be for him to walk onto it rather than be stopped by its side (this
/// build's own, after the game's wall lines, which are walked over while their top is less than 0.55 above the feet,
/// G-002): so a ramp or steps run onto a box as high as their top, a ramp's own back block doesn't stop him on a
/// steeper ramp, and a low step is walked up (the ground probe finds its top, SPEC-0033 Behavior 6 step up).
pub const STEP_OVER: f32 = 0.55;

/// `contact::resolve_floor_retry` for the user's solids and rocks: the same pushes, but not out of a side of an
/// upright box (its up axis above 0.9) whose top is less than `STEP_OVER` over the point. Returns whether any touched
/// and whether one was a floor.
pub fn resolve_solids(p: &mut Vec3, boxes: &[BoxShape], r: f32, lead: Vec3) -> (bool, bool) {
    let (mut hit, mut floor) = (false, false);
    let low = |q: Vec3, b: &BoxShape| b.axes[0][1] > 0.9 && b.extents[0] - dot(sub(q, b.origin), b.axes[0]) < STEP_OVER;
    for b in boxes {
        match crate::contact::push(*p, b, r) {
            Some((face, n, dist)) if face == 1 || !low(*p, b) => {
                *p = add(*p, mul(n, dist));
                hit = true;
                floor |= face == 1 && n[1].abs() > 0.9;
            }
            // Walked onto.
            Some(_) => {}
            None => {
                if let Some((face, n, _)) = crate::contact::push(add(*p, lead), b, r) {
                    hit = true;
                    floor |= face == 1 && n[1].abs() > 0.9;
                }
            }
        }
    }
    (hit, floor)
}

/// A character's feet pushed out sideways from the user's solids it stands in (the boxes of `Solid::boxes`, a body
/// of radius `r`): enemies and townsfolk walk on the level's own paths, so the solids are walls to them, never
/// floors (one whose top is under the feet, or whose bottom is over the head, is left alone). Returns whether it
/// moved.
pub fn push_out_sideways(p: &mut Vec3, boxes: &[BoxShape], r: f32, height: f32) -> bool {
    let mut moved = false;
    for b in boxes {
        // The box's height range at this point (its up axis is near the world's for a box; a ramp's slab leans).
        let (top, bottom) = (0..8)
            .map(|k| {
                let c = add(
                    b.origin,
                    add(mul(b.axes[0], if k & 1 != 0 { b.extents[0] } else { 0.0 }), add(mul(b.axes[1], if k & 2 != 0 { b.extents[1] } else { 0.0 }), mul(b.axes[2], if k & 4 != 0 { b.extents[2] } else { 0.0 }))),
                );
                c[1]
            })
            .fold((f32::MIN, f32::MAX), |(t, bt), y| (t.max(y), bt.min(y)));
        if top <= p[1] + 0.3 || bottom >= p[1] + height {
            continue;
        }
        // The side faces of the box seen from above: the A and B axes flattened.
        let flat = |v: Vec3| {
            let l = v[0].hypot(v[2]);
            (l > 1e-4).then(|| [v[0] / l, 0.0, v[2] / l])
        };
        let (Some(a), Some(bb)) = (flat(b.axes[1]), flat(b.axes[2])) else { continue };
        // The box's footprint: its low corner's x and z and the two flattened extents.
        let ea = b.extents[1] * b.axes[1][0].hypot(b.axes[1][2]);
        let eb = b.extents[2] * b.axes[2][0].hypot(b.axes[2][2]);
        let d = sub(*p, b.origin);
        let (u, v) = (d[0] * a[0] + d[2] * a[2], d[0] * bb[0] + d[2] * bb[2]);
        let (u0, u1) = if ea >= 0.0 { (0.0, ea) } else { (ea, 0.0) };
        let (v0, v1) = if eb >= 0.0 { (0.0, eb) } else { (eb, 0.0) };
        if u <= u0 - r || u >= u1 + r || v <= v0 - r || v >= v1 + r {
            continue;
        }
        // Out through the nearest side.
        let sides = [(u - (u0 - r), mul(a, -1.0)), ((u1 + r) - u, a), (v - (v0 - r), mul(bb, -1.0)), ((v1 + r) - v, bb)];
        let (depth, n) = sides.into_iter().fold((f32::MAX, [0.0; 3]), |best, s| if s.0 < best.0 { s } else { best });
        *p = add(*p, mul(n, depth));
        moved = true;
    }
    moved
}

/// How far a user's world's floor reaches from its middle each way (it is 1200 by 1200).
pub const USER_FLOOR_HALF: f32 = 600.0;

// The level format as data (docs/EDITOR-ROADMAP.md part 65): every kind of line, trigger, test and action, with its
// words, its fields and their types, ranges and defaults, and an example. The parser reads a line's, a trigger's, a
// test's and an action's first word only when these tables have it (`read_line`, the event's trigger, `read_test`,
// `read_action`, and campaign.rs's lines), and the tests read every example back and see that every kind the parser
// makes has a form, so the tables and the parser can't drift apart. `neopets-app --level-schema` prints them as JSON.

/// A field of a form: an UPPERCASE word of its syntax, with its type (one of `FIELD_TYPES`), its range, its default
/// and, for a word, the words it may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    pub name: &'static str,
    pub ty: &'static str,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub default: Option<f64>,
    pub default_word: Option<&'static str>,
    pub words: &'static [&'static str],
    pub about: &'static str,
}

const fn fd(name: &'static str, ty: &'static str, about: &'static str) -> Field {
    Field { name, ty, min: None, max: None, default: None, default_word: None, words: &[], about }
}

impl Field {
    const fn range(self, min: f64, max: f64) -> Field {
        Field { min: Some(min), max: Some(max), ..self }
    }
    const fn least(self, min: f64) -> Field {
        Field { min: Some(min), ..self }
    }
    const fn or(self, d: f64) -> Field {
        Field { default: Some(d), ..self }
    }
    const fn or_word(self, w: &'static str) -> Field {
        Field { default_word: Some(w), ..self }
    }
    const fn of(self, words: &'static [&'static str]) -> Field {
        Field { ty: "word", words, ..self }
    }
}

/// One way of writing a line, a trigger, a test or an action. `syntax`: lowercase words are written as they stand,
/// UPPERCASE words are fields (`fields`, else `COMMON_FIELDS`; one in quotes is words in quotes), `[ ]` may be left
/// out, `a|b` is one of them and `...` more of the same. `name` is unique in its table: the first word, and a second
/// where one word starts more than one form. `example` is whole lines for a line or a trigger (with the lines it needs
/// before it), the words after `if` for a test, and the action's own words for an action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub name: &'static str,
    pub group: &'static str,
    pub syntax: &'static str,
    pub fields: &'static [Field],
    pub example: &'static str,
    pub about: &'static str,
}

impl Form {
    /// The word the form starts with.
    pub fn word(&self) -> &'static str {
        self.syntax.split([' ', '|']).next().unwrap_or("")
    }
}

const fn fm(name: &'static str, group: &'static str, syntax: &'static str, fields: &'static [Field], example: &'static str, about: &'static str) -> Form {
    Form { name, group, syntax, fields, example, about }
}

/// The types a field may have, and what each is.
pub const FIELD_TYPES: &[(&str, &str)] = &[
    ("id", "a piece's or group's id in this level: a whole number from 1"),
    ("whole", "a whole number"),
    ("number", "a number; decimals allowed"),
    ("text", "words in double quotes: \\n is a new line, \\\" a quote, {NAME} shows value NAME"),
    ("name", "a name: letters, digits and _, not first a digit"),
    ("word", "one of the words listed with it"),
    ("world", "a world's number: a disc world's (--level-catalog world) or one of the user's (91000 to 91999)"),
    ("item", "an item's number (--level-catalog item)"),
    ("test", "a test (the tests' forms)"),
    ("action", "an action (the actions' forms)"),
    ("trigger", "a trigger (the triggers' forms)"),
    ("fight", "an enemy's fight words, any of them in any order: drop ITEM [CHANCE] (again for more; CHANCE 1 to 100, 100 left out), money N (0 to 10000), alarm G (0 to 254), stays"),
];

/// The comparisons a test takes (`op`).
pub const OP_WORDS: [&str; 6] = ["=", "!=", "<", "<=", ">", ">="];
/// `STATUS_NAMES`' words.
pub const STATUS_WORDS: [&str; 12] = {
    let mut w = [""; 12];
    let mut i = 0;
    while i < 12 {
        w[i] = STATUS_NAMES[i].0;
        i += 1;
    }
    w
};
/// The kinds of petpet a hero can have (`PET_KINDS`) as words.
const PET_WORDS: [&str; 5] = ["0", "1", "3", "6", "7"];

/// Fields many forms share; a form's own field of the same name comes first.
pub const COMMON_FIELDS: &[Field] = &[
    fd("ID", "id", "a piece's id (on a piece's own line: its id, each piece and group its own)"),
    fd("X", "number", "a place's x"),
    fd("Y", "number", "a place's y, up (a user's world's floor is 0)"),
    fd("Z", "number", "a place's z"),
    fd("YAW", "number", "degrees about the up axis").or(0.0),
    fd("PITCH", "number", "degrees up or down").or(0.0),
    fd("ROLL", "number", "degrees rolled").or(0.0),
    fd("W", "number", "a size's width (along x before the turn)"),
    fd("H", "number", "a size's height"),
    fd("D", "number", "a size's depth (along z before the turn)"),
    fd("PACK", "world", "a world's number"),
    fd("ITEM", "item", "an item's number"),
    fd("POINT", "id", "a point piece's id"),
    fd("N", "whole", "a whole number"),
    fd("SECONDS", "number", "seconds"),
    fd("R", "whole", "red").range(0.0, 255.0),
    fd("G", "whole", "green").range(0.0, 255.0),
    fd("B", "whole", "blue").range(0.0, 255.0),
    fd("STRENGTH", "number", "how strong").range(0.0, 1.0),
    fd("TEST", "test", "a test"),
    fd("ACTION", "action", "an action"),
    fd("TRIGGER", "trigger", "what sets the event off"),
    fd("FIGHT", "fight", "what an enemy drops and keeps when it falls"),
    fd("OP", "word", "a comparison").of(&OP_WORDS),
    fd("NAME", "name", "a value's or timer's name"),
    fd("KEY", "whole", "a music record's key (--level-catalog music)"),
    fd("CUE", "whole", "a sound's number in its bank (--level-catalog bank)").least(0.0),
    fd("BANK", "whole", "a sound bank (--level-catalog bank)").range(SOUND_BANKS.0 as f64, SOUND_BANKS.1 as f64).or(MAIN_BANK as f64),
    fd("GROUP", "id", "a group line's id"),
    fd("CAMERA", "id", "a camera piece's id"),
    fd("PATH", "id", "a path piece's id"),
    fd("MODEL", "id", "an added model's (or scenery's) id"),
    fd("CHARACTER", "id", "an added character's id"),
    fd("THING", "id", "an added model's, character's or item's id"),
    fd("MOTE", "item", "a Mote's item number").range(MOTES.0 as f64, MOTES.1 as f64),
    fd("QUEST", "id", "a quest piece's id"),
    fd("TALK", "id", "a talk piece's id"),
    fd("DEPTH", "number", "how deep the haze starts (0: the game's default; the disc's worlds use 20000 to 300000)").least(0.0).or(0.0),
    fd("RADIUS", "number", "a radius"),
    fd("DEGREES", "number", "degrees"),
    fd("INNER", "number", "the radius it is heard at full within (0 to the radius)").least(0.0).or(0.0),
    fd("VOLUME", "number", "how loud").range(0.0, 4.0).or(1.0),
    fd("LOOK", "word", "a floor's look").of(&GROUNDS),
    fd("PRIZE", "word", "money N (NeoPoints, 1 or more), item ITEM [N] (N 1 if left out) or flag N (a story flag turned on)").of(&["money", "item", "flag"]),
];

const SOUND_RADIUS: Field = fd("RADIUS", "number", "how far it is heard").range(0.0, 10_000.0);
const HAZE_FADE_FIELD: Field = fd("FADE", "number", "how far inside its edge it is all the way in").range(HAZE_FADES.0 as f64, HAZE_FADES.1 as f64).or(HAZE_FADE as f64);
const SUN_FIELDS: [Field; 2] = [
    fd("PITCH", "number", "degrees down from level (90 straight down)").range(-90.0, 90.0),
    fd("S", "number", "the sun's strength").range(SUN_STRENGTHS.0 as f64, SUN_STRENGTHS.1 as f64).or(SUN_STRENGTH as f64),
];
const ANIM_NUMBER: Field = fd("NUMBER", "whole", "the animation's number").range(0.0, 999.0);
const REPEAT_FIELD: Field = fd("S", "number", "units one copy of its picture covers").range(crate::terrain::REPEATS.0 as f64, crate::terrain::REPEATS.1 as f64);
const GAME_LIMIT: Field = fd("LIMIT", "whole", "the game's seconds").range(1.0, GAME_LIMIT_MOST as f64);
/// What a place's words do (the forms' `at`, `turn` and `size`).
pub const PLACE_ABOUT: &str = "at X Y Z puts it, turn YAW PITCH ROLL turns it, size W H D sizes it (any order; each may be left out)";

/// Every kind of line of a level file, by its first word (`read_line` reads no other).
pub const LINE_FORMS: &[Form] = &[
    // A user's world's own settings.
    fm("name", "world", "name \"NAME\"", &[], "name \"Reed Field\"", "the world's name, shown on the map and in the editor"),
    fm("ground", "world", "ground LOOK", &[fd("LOOK", "word", "the floor's look").of(&GROUNDS).or_word("stone")], "ground grass", "the floor's look"),
    fm("sky", "world", "sky K", &[fd("K", "whole", "1 to 3: one of the game's sky domes; a disc world's number: that world's sky as it draws it").least(1.0).or(1.0)], "sky 2", "the sky"),
    fm("sun", "world", "sun YAW PITCH [colour R G B] [strength S]", &SUN_FIELDS, "sun 30 50 colour 255 240 220 strength 0.3", "the world's sun, shining the way a camera turned YAW PITCH looks"),
    fm("ambient", "world", "ambient R G B", &[], "ambient 90 90 100", "the light every side takes (128 128 128 leaves the ground's colours as made)"),
    fm("music", "world", "music KEY", &[], "music 1207", "the world's music and its area sounds"),
    fm("light", "world", "light PACK", &[fd("PACK", "world", "the disc world whose character lights it takes (--level-catalog light)")], "light 1023", "the characters are lit as in disc world PACK"),
    fm("haze", "world", "haze PACK", &[fd("PACK", "world", "the disc world whose haze it takes (--level-catalog haze)")], "haze 1023", "a disc world's haze"),
    fm("haze own", "world", "haze R G B STRENGTH [depth DEPTH] [tint R G B STRENGTH]", &[], "haze 120 130 140 0.5 depth 40000", "the world's own haze"),
    fm("start", "world", "start at X Y Z [turn YAW PITCH ROLL]", &[], "start at 0 0 -20 turn 180 0 0", "where the hero arrives (left out: 0 0 0 facing +z)"),
    fm("base", "world", "base PACK [script]", &[fd("PACK", "world", "the disc world whose land, buildings, scenery and doors the world is built on")], "base 1023 script", "the world is built on disc world PACK's land instead of a flat floor; script: it keeps that world's own level script, characters and doors (an editable copy)"),
    fm("interior", "world", "interior", &[], "interior", "the world is an inside (a house's): a door of another world into it takes the hero in with the game's interior fades and camera, and its doors out bring him back to the door he came in by"),
    fm("join", "world", "join WORLD north|south|east|west", &[fd("WORLD", "world", "the user's world beyond that edge (its own join names this one on the opposite edge)")], "join 91001 east", "the user's world beyond one of this flat world's edges (600 from its middle): the hero walks across into it with no fade, as the game's worlds swap"),
    fm("script trigger", "world", "script trigger N off", &[fd("N", "whole", "the land's script trigger (--level-script-info PACK)")], "base 1023 script
script trigger 17 off", "the land's trigger N doesn't run (an event of yours can take its place; a world with base PACK script)"),
    fm("script character", "world", "script character REGION RECORD off", &[fd("REGION", "whole", "the character's region (--level-script-info PACK)"), fd("RECORD", "whole", "its record")], "base 1023 script
script character 1023 4 off", "the land's character isn't brought in (a character of yours can take its place; a world with base PACK script)"),
    fm("terrain", "world", "terrain CELL", &[fd("CELL", "number", "how far apart its points are: 1, 2, 4 or 8").range(1.0, 8.0)], "terrain 2", "the world's ground is a terrain the editor's brushes raise and paint"),
    fm("layer", "world", "layer N LOOK|texture PACK TEXTURE [repeat S]", &[fd("N", "whole", "the layer").range(1.0, crate::terrain::LAYERS as f64), fd("TEXTURE", "whole", "a ground texture of disc world PACK (--level-catalog texture)"), REPEAT_FIELD], "terrain 2\nlayer 1 grass repeat 4", "a look painted on the terrain (after the terrain line)"),
    // A disc world's own things.
    fm("object", "disc", "object N [at X Y Z] [turn YAW PITCH ROLL] [size W H D] [hide]", &[fd("N", "whole", "the disc world's placed object (the editor finds the numbers)")], "object 12 at 4 0 9 turn 90 0 0", "moves or hides one of the disc world's placed objects"),
    fm("scenery", "disc", "scenery TREE LEAF PIECE [at X Y Z] [turn YAW PITCH ROLL] [size W H D] [hide]", &[fd("TREE", "whole", "its tree (--level-scenery)"), fd("LEAF", "whole", "its leaf"), fd("PIECE", "whole", "its piece")], "scenery 0 3 2 hide", "moves or hides one piece of the disc world's scenery"),
    // Pieces.
    fm("add model", "piece", "add ID model PACK OBJECT at X Y Z [turn YAW PITCH ROLL] [size W H D] [solid own|box|off] [hide]", &[fd("OBJECT", "whole", "the model's object in world PACK (--level-catalog model)")], "add 1 model 1023 5 at 0 0 10 turn 90 0 0", "a copy of a model of a disc world; solid box stops the hero at a box round it, solid off lets him through"),
    fm("add scenery", "piece", "add ID scenery PACK TREE LEAF PIECE at X Y Z [turn YAW PITCH ROLL] [size W H D] [solid own|box|off] [hide]", &[fd("TREE", "whole", "its tree (--level-scenery PACK)"), fd("LEAF", "whole", "its leaf"), fd("PIECE", "whole", "its piece")], "add 2 scenery 1023 0 3 2 at 5 0 5", "a copy of one piece of a disc world's scenery, its look only"),
    fm("add scenery near", "piece", "add ID scenery PACK near X Z RADIUS [walls W D YAW] at X Y Z [turn YAW PITCH ROLL] [size W H D] [solid own|box|off] [hide]", &[fd("RADIUS", "number", "how far round X Z").range(SCENERY_NEAR.0 as f64, SCENERY_NEAR.1 as f64)], "add 3 scenery 1023 near 10 20 6 at 0 0 0", "a copy of every piece of a disc world's scenery within RADIUS of X Z"),
    fm("add character", "piece", "add ID character REGION RECORD at X Y Z [turn YAW PITCH ROLL] [size W H D] [walks PATH] [emerge E] [own [stay [RADIUS]]] [FIGHT] [hide]", &[fd("REGION", "whole", "its region (--level-catalog character)"), fd("RECORD", "whole", "its record in the region"), fd("E", "number", "how near the hero comes before it comes up from the ground").range(EMERGE_DISTANCE.0 as f64, EMERGE_DISTANCE.1 as f64), fd("RADIUS", "number", "how far from its place it goes (own stay)").range(0.0, STAY_RADIUS as f64)], "add 4 character 754 0 at 9 0 -6 turn 180 0 0 drop 52 money 5 stays", "a character of the disc: own acts as the game placed it, walks follows a path"),
    fm("add item", "piece", "add ID item ITEM at X Y Z [turn YAW PITCH ROLL] [size W H D] [price P|never [stock STOCK]] [hide]", &[fd("P", "whole", "its price in NeoPoints (a shop's item)").range(SALE_PRICES.0 as f64, SALE_PRICES.1 as f64), fd("STOCK", "whole", "how many can be bought").range(SALE_STOCK.0 as f64, SALE_STOCK.1 as f64)], "add 5 item 98 at -5 0 5", "an item lying on the ground; picked up once in the saved game"),
    fm("solid", "piece", "solid ID box|ramp|cylinder|steps at X Y Z [turn YAW PITCH ROLL] [size W H D] [invisible]", &[], "solid 6 box at 0 0 0 size 4 1 4", "something to stand on and walk into"),
    fm("point", "piece", "point ID at X Y Z [turn YAW PITCH ROLL] [sound CUE [bank BANK] radius RADIUS [inner INNER] [volume VOLUME]]", &[SOUND_RADIUS], "point 7 at 0 0 -10 turn 180 0 0", "an entry point (doors and go arrive at it), with a looping sound if it has one"),
    fm("path", "piece", "path ID PATHLOOK width WIDTH [loop] [at X Y Z] [turn YAW PITCH ROLL] [size W H D] points X Y Z X Y Z ...", &[fd("PATHLOOK", "word", "the path's look").of(&PATH_LOOKS), fd("WIDTH", "number", "how wide").range(PATH_WIDTH.0 as f64, PATH_WIDTH.1 as f64)], "path 8 dirt width 2 points 0 0 0 10 0 0 10 0 10", "a walking path through 2 to 64 points; added characters can walk it"),
    fm("savepoint", "piece", "savepoint ID at X Y Z [turn YAW PITCH ROLL]", &[], "savepoint 9 at 3 0 3", "the game's save point"),
    fm("door go", "piece", "door ID go PACK POINT [exit] [touch] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("POINT", "id", "the point of world PACK it arrives at (0: the world's start)")], "door 10 go 91001 2 at 0 0 20 size 3 4 1", "a door: standing in it shows Enter (exit: Exit; touch: it goes at once)"),
    fm("door land", "piece", "door ID land N [exit] [touch] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("N", "whole", "the land's own door (--level-catalog door PACK)")], "base 1023\ndoor 11 land 2 at 0 0 20 size 3 4 1", "the land's own door N (a world with base only)"),
    fm("mapicon", "piece", "mapicon ID main|side|treasure \"LABEL\" at X Y Z", &[], "mapicon 12 main \"Mill\" at 10 0 10", "an icon on the world's map page"),
    fm("chest", "piece", "chest ID PACK GROUP [item ITEM COUNT|money MONEY] [key KEY] [camera own|off|CAMERA [CAMERA2]] at X Y Z [turn YAW PITCH ROLL]", &[fd("GROUP", "whole", "the chest's group in world PACK (--level-catalog chest)"), fd("COUNT", "whole", "how many"), fd("MONEY", "whole", "NeoPoints"), fd("KEY", "item", "the item that opens it (taken)"), fd("CAMERA2", "id", "the camera before the hero's returns")], "chest 13 1023 4 item 12 1 at 2 0 8", "a chest of a disc world's look that opens once and gives its reward"),
    fm("dig", "piece", "dig ID PACK GROUP [item ITEM COUNT|money MONEY] [map MAP] at X Y Z [turn YAW PITCH ROLL]", &[fd("GROUP", "whole", "the dig site's group in world PACK (--level-catalog dig)"), fd("COUNT", "whole", "how many"), fd("MONEY", "whole", "NeoPoints"), fd("MAP", "id", "the added item that is its map")], "dig 14 1023 2 money 50 at 6 0 6", "a dig site: the hero digs up its reward once he holds its map"),
    fm("breakable", "piece", "breakable ID PACK INDEX [item ITEM COUNT|money MONEY] [once] [after AFTER] [element ELEMENT] at X Y Z [turn YAW PITCH ROLL]", &[fd("INDEX", "whole", "the breakable in world PACK (--level-catalog breakable)"), fd("COUNT", "whole", "how many"), fd("MONEY", "whole", "NeoPoints"), fd("AFTER", "id", "the breakable whose break shows this one"), fd("ELEMENT", "word", "the Mote element that breaks it").of(&ELEMENTS)], "breakable 15 1023 0 money 5 once at 4 0 4", "something the hero breaks, dropping its reward"),
    fm("hill", "piece", "hill ID SHAPE at X Y Z [turn YAW PITCH ROLL] size W H D", &[fd("SHAPE", "word", "the hill's shape").of(&HILL_SHAPES)], "hill 16 round at 30 0 30 size 20 6 20", "a hill of a user's world's ground"),
    fm("water", "piece", "water ID wade|deep [back POINT] [look PACK] [flow SPEED [WAY]] at X Y Z [turn YAW PITCH ROLL] size W H D", &[fd("POINT", "id", "where the hero comes back after falling into deep water"), fd("PACK", "world", "the disc world whose water it looks like"), fd("SPEED", "number", "units a second it flows").range(FLOW_SPEEDS.0 as f64, FLOW_SPEEDS.1 as f64), fd("WAY", "number", "degrees from the water's forward it flows").range(-360.0, 360.0).or(0.0)], "water 17 wade at 0 0 40 size 20 1 20", "a sheet of water: wading water, or deadly deep water"),
    fm("cut", "piece", "cut ID [back POINT] [objects] [boxes] at X Y Z [turn YAW PITCH ROLL] size W H D", &[], "cut 18 at 0 0 0 size 4 4 4", "takes a disc world's floors and walls out of a box"),
    fm("camera", "piece", "camera ID [fov FOV] at X Y Z [turn YAW PITCH ROLL]", &[fd("FOV", "number", "its field of view in degrees").range(CAMERA_FOVS.0 as f64, CAMERA_FOVS.1 as f64).or(CAMERA_FOV as f64)], "camera 19 at 0 4 -10 turn 0 -10 0", "a view events cut and glide to"),
    fm("boss", "piece", "boss ID FIGHT [near NEAR] [back POINT] [kit] at X Y Z [turn YAW PITCH ROLL] [hide]", &[fd("FIGHT", "word", "the game's boss fight").of(&BOSS_FIGHTS), fd("NEAR", "number", "how near the hero comes before it starts (0: only a fight action)").range(0.0, BOSS_NEAR_MOST as f64).or(BOSS_NEAR as f64)], "boss 20 cloud at 0 0 30", "one of the game's boss fights"),
    fm("lamp", "piece", "lamp ID [colour R G B] [strength S] [radius RADIUS] [off] at X Y Z", &[fd("S", "number", "how bright").range(LAMP_STRENGTHS.0 as f64, LAMP_STRENGTHS.1 as f64).or(LAMP_STRENGTH as f64), fd("RADIUS", "number", "how far it lights").range(LAMP_RADII.0 as f64, LAMP_RADII.1 as f64).or(LAMP_RADIUS as f64)], "lamp 21 colour 255 200 120 radius 12 at 0 3 0", "a point light"),
    fm("hazezone", "piece", "hazezone ID haze off|PACK|R G B STRENGTH [depth DEPTH] [tint R G B STRENGTH] [fade FADE] [hero] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[HAZE_FADE_FIELD], "hazezone 22 haze 40 40 60 0.6 at 0 0 0 size 30 10 30", "another haze inside its box"),
    fm("lightzone", "piece", "lightzone ID [sun YAW PITCH [colour R G B] [strength S]] [ambient R G B] [light PACK] [fade FADE] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[SUN_FIELDS[0], SUN_FIELDS[1], fd("FADE", "number", "how far inside its edge it is all the way in").range(LIGHT_FADES.0 as f64, LIGHT_FADES.1 as f64).or(LIGHT_FADE as f64)], "lightzone 23 ambient 40 40 60 at 0 0 0 size 30 10 30", "another light inside its box"),
    fm("musiczone", "piece", "musiczone ID KEY|off at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[], "musiczone 24 1207 at 0 0 0 size 30 10 30", "other music inside its box"),
    fm("fall", "piece", "fall ID [look PACK] [speed SPEED] [sound CUE [bank BANK] radius RADIUS [inner INNER] [volume VOLUME]] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("SPEED", "number", "units a second its picture flows down").range(FALL_SPEEDS.0 as f64, FALL_SPEEDS.1 as f64).or(FALL_SPEED as f64), SOUND_RADIUS], "fall 25 speed 6 at 0 0 50 size 6 10 1", "falling water, a look only"),
    fm("paint", "piece", "paint ID LOOK|texture PACK TEXTURE [square] [repeat S] [soft SOFT] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("TEXTURE", "whole", "a ground texture of disc world PACK (--level-catalog texture)"), REPEAT_FIELD, fd("SOFT", "number", "how soft its edge is").range(0.0, 1.0).or(0.0)], "paint 26 sand at 0 0 0 size 10 1 10", "a look painted on the floor"),
    fm("talk", "piece", "talk ID CHARACTER [at X Y Z] [once [ever]] [if TEST [and TEST ...]]", &[], "add 4 character 754 0 at 9 0 -6\ntalk 27 4 once", "a conversation with added character CHARACTER (node lines under it)"),
    fm("talk town", "piece", "talk ID town \"NAME\" [at X Y Z] [once [ever]] [if TEST [and TEST ...]]", &[fd("NAME", "text", "the disc world's own character, by its name (--level-catalog townsfolk PACK)")], "talk 28 town \"Wymond\"", "a conversation with one of a disc world's own characters"),
    fm("spawner", "piece", "spawner ID character REGION RECORD [count COUNT] [alive ALIVE] [every EVERY] [waves WAVES] [rest REST] [off] [FIGHT] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("REGION", "whole", "the enemy's region (--level-catalog character)"), fd("RECORD", "whole", "its record"), fd("COUNT", "whole", "enemies a wave").range(SPAWN_COUNTS.0 as f64, SPAWN_COUNTS.1 as f64).or(SPAWN_COUNT as f64), fd("ALIVE", "whole", "how many stand at once").range(SPAWN_ALIVE.0 as f64, SPAWN_ALIVE.1 as f64), fd("EVERY", "number", "seconds between enemies").range(SPAWN_EVERIES.0 as f64, SPAWN_EVERIES.1 as f64).or(SPAWN_EVERY as f64), fd("WAVES", "whole", "how many waves").range(SPAWN_WAVES.0 as f64, SPAWN_WAVES.1 as f64).or(1.0), fd("REST", "number", "seconds between waves").range(SPAWN_RESTS.0 as f64, SPAWN_RESTS.1 as f64).or(SPAWN_REST as f64)], "spawner 29 character 754 0 count 4 waves 2 at 0 0 30", "brings enemies in waves when the hero walks in"),
    fm("shop", "piece", "shop ID [times TIMES] [keeper CHARACTER] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("TIMES", "number", "what the items' prices are multiplied by").range(SHOP_TIMES.0 as f64, SHOP_TIMES.1 as f64).or(1.0)], "shop 30 times 1.5 at 0 0 0 size 8 4 8", "a shop: the priced items standing in its area are for sale"),
    fm("hazard", "piece", "hazard ID [cylinder|box] [hurt HURT] [knock KNOCK] [status STATUS [LASTS]] [kill [POINT]|deadly hot|water|plain [POINT]|drop POINT] [wait WAIT|once] [cycle ON OFF [START]] [swing DEGREES SWING] [model MODEL] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("HURT", "whole", "HP a hit takes").range(0.0, HAZARD_HURT_MOST as f64).or(0.0), fd("KNOCK", "number", "how far a hit pushes").range(HAZARD_KNOCKS.0 as f64, HAZARD_KNOCKS.1 as f64).or(0.0), fd("STATUS", "word", "a status it gives").of(&STATUS_WORDS), fd("LASTS", "whole", "the status's seconds (left out: its own)").range(0.0, STATUS_SECONDS_MOST as f64), fd("WAIT", "number", "seconds between hits").range(HAZARD_WAITS.0 as f64, HAZARD_WAITS.1 as f64).or(HAZARD_WAIT as f64), fd("ON", "number", "seconds on").range(CYCLE_SECONDS.0 as f64, CYCLE_SECONDS.1 as f64), fd("OFF", "number", "seconds off").range(0.0, CYCLE_SECONDS.1 as f64), fd("START", "number", "where in the cycle it starts").range(0.0, CYCLE_SECONDS.1 as f64).or(0.0), fd("DEGREES", "number", "degrees it swings each way").range(SWING_DEGREES.0 as f64, SWING_DEGREES.1 as f64), fd("SWING", "number", "seconds a swing takes").range(SWING_SECONDS.0 as f64, SWING_SECONDS.1 as f64)], "hazard 31 hurt 2 knock 1 at 0 0 12 size 4 3 4", "an area that hurts, pushes, gives a status or kills"),
    fm("plants", "piece", "plants ID world PACK key FOLIAGE [shade R G B A] [fill FILL] [apart APART] at X Y Z [turn YAW PITCH ROLL] [size W H D] [spots X Y Z YAW SCALE ...]", &[fd("FOLIAGE", "whole", "the foliage key (--level-catalog foliage)"), fd("A", "whole", "the shade's fourth byte").range(0.0, 255.0), fd("FILL", "whole", "how many plants to scatter").range(0.0, FILL_MOST as f64), fd("APART", "number", "how far apart they stand").least(0.0).or(FILL_APART as f64), fd("SCALE", "number", "a plant's scale")], "plants 32 world 1023 key 0 fill 20 at 0 0 0 size 10 2 10", "a bed of a disc world's foliage"),
    fm("effect", "piece", "effect ID EFFECT [scale SCALE] [once] [off] at X Y Z [turn YAW PITCH ROLL]", &[fd("EFFECT", "whole", "the effect (--level-catalog effect)"), fd("SCALE", "number", "its scale").range(EFFECT_SCALES.0 as f64, EFFECT_SCALES.1 as f64).or(1.0)], "effect 33 12 at 0 1 0", "one of the game's particle effects"),
    fm("wheel", "piece", "wheel ID [copy 1023|758|1358] [model MODEL] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[], "wheel 34 at 0 0 15", "the game's prize wheel"),
    fm("trial", "piece", "trial ID [limit LIMIT] [down] [finish POINT] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[GAME_LIMIT.or(TRIAL_LIMIT as f64)], "trial 35 limit 60 at 0 0 15", "the game's time trial"),
    fm("find", "piece", "find ID things THING ... [spots POINT ...] [limit LIMIT] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[GAME_LIMIT], "add 5 item 98 at -5 0 5\nfind 36 things 5 limit 90 at 0 0 0", "a find game: pick up all its things"),
    fm("targets", "piece", "targets ID things THING ... [hits HITS] [limit LIMIT] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("HITS", "whole", "blows a target takes").range(1.0, TARGET_HITS_MOST as f64).or(1.0), GAME_LIMIT], "add 1 model 1023 5 at 0 0 10\ntargets 37 things 1 hits 2 at 0 0 0", "a targets game: break all its things"),
    fm("delivery", "piece", "delivery ID ITEM [count COUNT] [from CHARACTER] to TO [off]", &[fd("COUNT", "whole", "how many to carry").range(1.0, 99.0).or(1.0), fd("TO", "id", "the added character it goes to")], "delivery 38 98 count 2 to 4", "a delivery: carry the item to a character"),
    fm("shrine", "piece", "shrine ID [need NEED] [hold MIN MAX] [off] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("NEED", "whole", "how many Mortogs must hold").range(1.0, SHRINE_NEED_MOST as f64).or(SHRINE_NEED as f64), fd("MIN", "number", "the shortest hold in seconds").or(SHRINE_HOLD.0 as f64), fd("MAX", "number", "the longest hold in seconds (at most 600)").or(SHRINE_HOLD.1 as f64)], "shrine 39 at 0 0 20", "the game's Mortog shrine"),
    fm("ladder", "piece", "ladder ID [solid] [model MODEL] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[], "ladder 40 at 0 0 5", "a ladder the hero climbs"),
    fm("climbwall", "piece", "climbwall ID [ceiling] [solid] [model MODEL] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[], "climbwall 41 at 0 0 5", "a wall (or with ceiling a ceiling) the hero climbs along"),
    fm("ledge", "piece", "ledge ID [solid] [model MODEL] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[], "ledge 42 at 0 0 5", "a ledge the hero hangs from"),
    fm("grabline", "piece", "grabline ID [model MODEL] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[], "grabline 43 at 0 5 0", "a line the hero hangs from and goes along"),
    fm("anchor", "piece", "anchor ID [model MODEL] at X Y Z", &[], "anchor 44 at 0 8 10", "a Rope Gun anchor"),
    fm("mover", "piece", "mover ID slide|turn|swing WAY SECONDS [loop|once] [pause PAUSE] [smooth] things THING ... [off] at X Y Z [turn YAW PITCH ROLL]", &[fd("WAY", "number", "slide: X Y Z (at most 1000 each); turn: degrees (not 0, at most 3600); swing: degrees each way (above 0, at most 180)"), fd("SECONDS", "number", "seconds a run takes").range(MOVER_SECONDS.0 as f64, MOVER_SECONDS.1 as f64), fd("PAUSE", "number", "seconds it waits at each end").range(0.0, MOVER_PAUSE_MOST as f64).or(0.0)], "add 1 model 1023 5 at 0 0 10\nmover 45 slide 0 4 0 2 things 1 at 0 0 10", "carries its things back and forth, round or swinging"),
    fm("block", "piece", "block ID [model MODEL] [room WIDTH DEPTH] at X Y Z [size W H D]", &[fd("WIDTH", "number", "how far it can be pushed across").range(0.0, ROOM_MOST as f64), fd("DEPTH", "number", "how far it can be pushed along").range(0.0, ROOM_MOST as f64)], "block 46 at 0 0 6", "a block the hero pushes"),
    fm("plate", "piece", "plate ID [model MODEL] [on MODEL2] [hero|blocks] [stays] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("MODEL2", "id", "the added model shown while it is on")], "plate 47 at 0 0 8", "a pressure plate"),
    fm("hitswitch", "piece", "hitswitch ID [model MODEL] [on MODEL2] [stays] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("MODEL2", "id", "the added model shown while it is on")], "hitswitch 48 at 2 0 8", "a switch the hero's blow flips"),
    fm("statue", "piece", "statue ID [model MODEL] [start START] [step STEP] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("START", "number", "degrees it starts turned").range(-3600.0, 3600.0).or(0.0), fd("STEP", "number", "degrees a press turns it").range(-360.0, 360.0).or(STATUE_STEP as f64)], "statue 49 start 90 at 4 0 8", "a statue Square turns"),
    fm("gate", "piece", "gate ID [model MODEL] [slide X Y Z|swing DEGREES] [seconds SECONDS] [open] [by SWITCH ...] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("DEGREES", "number", "degrees it swings open (not 0)").range(-180.0, 180.0), fd("SECONDS", "number", "seconds it takes").range(MOVER_SECONDS.0 as f64, MOVER_SECONDS.1 as f64).or(GATE_SECONDS as f64), fd("SWITCH", "id", "a plate, hit switch or statue that opens it")], "plate 47 at 0 0 8\ngate 50 swing 90 by 47 at 0 0 12", "a gate that opens and shuts"),
    fm("reaction", "piece", "reaction ID idle MODEL react MODEL2 [speed SPEED] at X Y Z [size W H D]", &[fd("MODEL2", "id", "the added model played once when a blow sets it off"), fd("SPEED", "number", "the reaction's speed").range(0.0, 10.0).or(1.0)], "reaction 51 idle 1 react 2 at 0 0 4", "an idle look looped, a reaction played once when it is hit"),
    fm("book", "piece", "book ID BOOK at X Y Z [size W H D]", &[fd("BOOK", "whole", "the book it holds").range(1.0, BOOK_MOST as f64)], "book 52 12 at 0 0 6", "a book station"),
    fm("mode", "piece", "mode ID [camera fixed|above|side|follow [DISTANCE]] [fov FOV] [controls move|aim|none] [hide] [hold] [lives NAME [hit]] [score SCORE] [prize LEAST PRIZE]... at X Y Z [turn YAW PITCH ROLL]", &[fd("NAME", "name", "the value that is the hero's lives while it is on (a death, or with hit a hit, takes one)"), fd("SCORE", "name", "the value that is its score: its end screen shows it, keeps its best and gives the prizes by it"), fd("LEAST", "whole", "the least score that wins the prize (may be below 0)"), fd("DISTANCE", "number", "how far from the hero an above, side or follow camera stands").range(MODE_DISTANCES.0 as f64, MODE_DISTANCES.1 as f64).or(MODE_DISTANCE as f64), fd("FOV", "number", "the camera's field of view, degrees high").range(CAMERA_FOVS.0 as f64, CAMERA_FOVS.1 as f64).or(CAMERA_FOV as f64)], "mode 56 camera fixed controls none at 0 20 0 turn 0 90 0", "a minigame's camera and controls while an event's mode ID on has it on (this build's own)"),
    fm("list", "piece", "list ID PIECE [PIECE ...] [at X Y Z]", &[fd("PIECE", "id", "one of the level's pieces it picks from (at most 64)")], "list 70 1 2 3", "pieces to pick one of at random: an action or test naming the list means its pick (this build's own)"),
    fm("sign", "piece", "sign ID \"WORDS\" [on MODEL] [reach REACH] at X Y Z [turn YAW PITCH ROLL] [size W H D]", &[fd("WORDS", "text", "the sign's words (at most 200 letters)"), fd("REACH", "number", "how near the hero reads it").range(SIGN_REACHES.0 as f64, SIGN_REACHES.1 as f64).or(SIGN_REACH as f64)], "sign 53 \"To the mill\" at -4 0 2 turn 90 0 0", "a sign the hero examines"),
    fm("quest", "piece", "quest ID \"NAME\" [side] [about \"WORDS\"] [reward PRIZE]... [at X Y Z]", &[fd("NAME", "text", "the quest's name: what actions and tests call it, and the journal's title")], "quest 54 \"The Lost Key\" about \"Wymond lost his key.\" reward money 100", "a quest of steps in the game's journal (step lines under it)"),
    fm("event", "piece", "event ID TRIGGER [at X Y Z] [turn YAW PITCH ROLL] [size W H D] [once [ever]] [if TEST [and TEST ...]] do ACTION [; ACTION ...]", &[], "event 55 enter once do text \"Welcome!\"", "when TRIGGER happens and its tests hold, its actions run (once: the first time each visit; once ever: in the saved game)"),
    // Lines under a piece's line.
    fm("node", "talk", "node TALK N SPEAKER \"WORDS\" [emote E] [hero HE] [then M|ask \"CHOICE\" M ...] [do ACTION [; ACTION ...]]", &[fd("N", "whole", "the node's number").least(1.0), fd("SPEAKER", "text", "\"Name\", or the word hero or none"), fd("E", "whole", "the character's emote"), fd("HE", "whole", "the hero's emote"), fd("M", "whole", "the node it goes to (0 ends the talk)"), fd("CHOICE", "text", "a choice's words (2 to 4 choices)")], "add 4 character 754 0 at 9 0 -6\ntalk 27 4\nnode 27 1 \"Wymond\" \"Lost my key!\" ask \"I'll look\" 2 \"Not now\" 0\nnode 27 2 hero \"Leave it to me.\" do step \"The Lost Key\" 1", "a line of a talk (after the talk's line)"),
    fm("step", "quest", "step QUEST N \"WORDS\" [in WORLD] [marker ID] [reward PRIZE]...", &[fd("N", "whole", "the step's number").range(1.0, QUEST_STEPS as f64), fd("WORLD", "world", "the world the step is done in, when it isn't this one (a quest across worlds, part 124): its marker is a piece of that world"), fd("ID", "id", "the piece the step's map marker points to")], "quest 54 \"The Lost Key\"\nstep 54 1 \"Find the key\" reward money 20\nstep 54 2 \"Fetch the hay at the farm\" in 91001 marker 3", "a step of a quest (after the quest's line)"),
    // The editor's own (the game never reads these).
    fm("name piece", "editor", "name ID \"NAME\"", &[], "point 7 at 0 0 -10\nname 7 \"Gate\"", "a piece's name in the editor (after the piece's line)"),
    fm("group", "editor", "group ID \"NAME\" [in GROUP] [hide] [lock]", &[], "group 60 \"Market\" lock", "a folder of the editor's Hierarchy"),
    fm("editor", "editor", "editor ID [in GROUP] [hide] [lock]", &[], "group 60 \"Market\"\npoint 7 at 0 0 -10\neditor 7 in 60", "puts a piece in a group, hides or locks it in the editor"),
    fm("animname", "editor", "animname hero|CHARACTER ANIM NUMBER", &[fd("ANIM", "name", "the animation's name (not stop, loop, wait or hero)"), ANIM_NUMBER], "animname hero wave 12", "a name for the hero's or an added character's own animation"),
];

/// Every trigger of an event, the words after `event ID` (the event's trigger reads no other first word).
pub const TRIGGER_FORMS: &[Form] = &[
    fm("box", "area", "box", &[], "event 1 box at 0 0 5 size 4 4 4 do text \"In!\"", "the hero walks into its area (give it at and size)"),
    fm("cylinder", "area", "cylinder", &[], "event 1 cylinder at 0 0 5 size 4 4 4 do text \"In!\"", "the hero walks into its round area"),
    fm("leave", "area", "leave box|cylinder", &[], "event 1 leave box at 0 0 5 size 4 4 4 do text \"Out\"", "the hero walks out of its area"),
    fm("enters", "area", "enters CHARACTER box|cylinder", &[], "event 1 enters 4 box at 0 0 5 size 4 4 4 do text \"It came\"", "added character CHARACTER walks into its area"),
    fm("hit", "area", "hit box|cylinder", &[], "event 1 hit box at 0 1 5 size 1 2 1 do text \"Bong\"", "the hero's blow meets its area"),
    fm("press", "area", "press \"WORDS\" box|cylinder", &[fd("WORDS", "text", "the Square prompt (at most 40 letters)")], "event 1 press \"Pull\" box at 0 0 -6 size 2 3 2 do text \"Click\"", "the hero presses Square in its area"),
    fm("talk", "talk", "talk CHARACTER", &[], "event 1 talk 4 once do text \"Hello\"", "the hero talks to added character CHARACTER"),
    fm("talk town", "talk", "talk town \"NAME\"", &[fd("NAME", "text", "a disc world's own character, by its name (--level-catalog townsfolk PACK)")], "event 1 talk town \"Wymond\" once do text \"Hello\"", "the hero talks to one of a disc world's own characters (a disc world's file only)"),
    fm("pickup", "thing", "pickup ID", &[], "event 1 pickup 5 do add coins 1", "the hero picks up added item ID"),
    fm("defeat", "thing", "defeat ID", &[], "event 1 defeat 4 do text \"Won\"", "added character ID is defeated, or boss fight ID won"),
    fm("locked", "thing", "locked ID", &[], "event 1 locked 13 do text \"Locked\"", "the hero pressed Square at chest ID without its key"),
    fm("broken", "thing", "broken ID", &[], "event 1 broken 15 do text \"Smash\"", "added breakable ID breaks"),
    fm("cleared", "thing", "cleared ID [WAVE]", &[fd("WAVE", "whole", "only that wave (from 1); left out: every wave").least(1.0)], "event 1 cleared 29 2 do text \"All down\"", "a wave of spawner ID is all down"),
    fm("bought", "thing", "bought [ID]", &[], "event 1 bought 5 do text \"Thanks\"", "something is bought: anything, added item ID or anything of shop ID"),
    fm("died", "hero", "died [spare]", &[], "event 1 died spare do heal; drop 7", "the hero dies (spare: he is spared at 0 HP)"),
    fm("won", "game", "won ID", &[], "event 1 won 35 do give 12 1", "minigame or boss fight ID is won"),
    fm("lost", "game", "lost ID", &[], "event 1 lost 35 do text \"Again?\"", "minigame or boss fight ID ends without a win"),
    fm("used", "hero", "used [ITEM] [instead]", &[], "event 1 used 98 instead do text \"Not here\"", "the hero uses an item (instead: the event takes the use)"),
    fm("switched", "thing", "switched ID [on|off]", &[], "event 1 switched 47 on do text \"Click\"", "puzzle piece ID goes on or off (either way if left out)"),
    fm("dug", "thing", "dug ID", &[], "event 1 dug 14 do text \"Found it\"", "dig site ID's dig is over"),
    fm("petpet", "hero", "petpet [KIND]", &[fd("KIND", "word", "only this kind of petpet").of(&PET_WORDS)], "event 1 petpet do text \"A friend\"", "a petpet joins the hero"),
    fm("button", "hero", "button BUTTON [hold SECONDS] [mode MODE]", &[fd("BUTTON", "word", "the button, by the game's action on it (whatever key or pad button the player bound to it; cross, circle, square, triangle, l1 and r1 are read too)").of(&BUTTON_WORDS), fd("SECONDS", "number", "only once it has been held this long (once a hold)").range(0.05, BUTTON_HOLD_MOST as f64), fd("MODE", "id", "only while this mode piece is on")], "mode 2 camera above controls none at 0 0 0
event 1 button jump mode 2 do add presses 1", "a button is pressed, or held SECONDS (this build's own, for minigames)"),
    fm("enter", "world", "enter", &[], "event 1 enter once ever do text \"Welcome\"", "the hero comes into the world"),
    fm("when", "world", "when", &[], "event 1 when if value gong >= 3 do text \"Done\"", "its tests come true"),
    fm("timer", "world", "timer NAME", &[], "event 1 timer bell do text \"Time\"", "timer NAME runs out (a timer action starts it)"),
    fm("out", "world", "out NAME", &[], "event 1 out lives do text \"No lives left\"", "value NAME runs out: an action or a lost life takes it from above 0 to 0 or below (this build's own)"),
    fm("touch", "world", "touch A|hero B|hero [within R]", &[fd("A", "id", "a piece: an added thing, effect, point or block (with its copies), or a list of them"), fd("B", "id", "the other piece, as A (in the actions B, else A, means the one that touched)"), fd("R", "number", "how far apart across they may be and still touch").range(0.0, 50.0).or(0.0)], "event 1 touch hero 3 do add caught 1", "the two come to touch (again only after they have been apart); in the actions the piece means the one that touched (this build's own)"),
    fm("hit piece", "world", "hit PIECE [times N]", &[fd("PIECE", "id", "an added model, character, item or scenery (with its copies), or a list of them"), fd("N", "whole", "the hits it takes").range(1.0, 1000.0).or(1.0)], "event 1 hit 3 times 3 do hide 3", "the hero's blows have hit the piece N times (and again at each N more); in the actions PIECE means the one hit (this build's own)"),
    fm("gone", "world", "gone ID", &[fd("ID", "id", "an added thing or effect a spawn copies")], "event 1 gone 3 do add missed 1", "a copy of piece ID goes because its time ran out; in the actions ID means that copy (this build's own)"),
];

/// Every test, the words after `if` or `and` (`read_test` reads no other first word).
pub const TEST_FORMS: &[Form] = &[
    fm("flag", "test", "flag N on|off", &[fd("N", "whole", "one of the game's story flags").range(0.0, 742.0)], "flag 300 on", "a story flag"),
    fm("value", "test", "value NAME OP N", &[fd("N", "whole", "a number (may be below 0)")], "value gong >= 3", "a number the level keeps (0 until set)"),
    fm("item", "test", "item ITEM OP N", &[], "item 12 > 0", "how many of an item the hero carries"),
    fm("money", "test", "money OP N", &[], "money >= 100", "the hero's NeoPoints"),
    fm("quest", "test", "quest \"NAME\" new|active|done", &[], "quest \"Errand\" active", "where a quest stands"),
    fm("step", "test", "step \"NAME\" OP N", &[], "step \"The Lost Key\" >= 2", "the step quest NAME is on (0 before it starts)"),
    fm("alive", "test", "alive ID OP N", &[], "alive 29 = 0", "how many of spawner ID's enemies stand (an added character: 1 or 0)"),
    fm("hp", "test", "hp ID OP N", &[], "hp 4 < 10", "added character ID's health"),
    fm("hp hero", "test", "hp hero OP N", &[], "hp hero <= 5", "the hero's health"),
    fm("near", "test", "near ID RADIUS", &[fd("RADIUS", "number", "how far from it").least(0.0)], "near 7 4", "the hero's feet within RADIUS of point, thing or block ID"),
    fm("hero", "test", "hero tor|roberta", &[], "hero roberta", "which hero is played"),
    fm("chance", "test", "chance N", &[fd("N", "whole", "in 100").range(0.0, 100.0)], "chance 50", "a roll of N in 100, made each time it is looked at"),
    fm("time", "test", "time OP SECONDS", &[fd("SECONDS", "whole", "whole seconds since the hero came into the world")], "time > 30", "how long the hero has been in the world"),
    fm("movie", "test", "movie N seen|unseen", &[fd("N", "whole", "the movie").range(0.0, (MOVIES - 1) as f64)], "movie 1 seen", "whether a movie has played in this game"),
    fm("clock", "test", "clock OP SECONDS", &[fd("SECONDS", "whole", "whole seconds on the HUD clock")], "clock >= 60", "the HUD clock"),
    fm("score", "test", "score ID OP N", &[], "score 36 >= 3", "minigame ID's score"),
    fm("mote", "test", "mote [armour|shield|weapon] ELEMENT|none", &[fd("ELEMENT", "word", "the Mote's element").of(&ELEMENTS)], "mote shield fire", "the element of the Mote in that word of the hero (weapon if left out)"),
    fm("dig", "test", "dig ID new|held|dug", &[], "dig 14 held", "where dig site ID stands"),
    fm("switch", "test", "switch ID on|off", &[], "switch 47 on", "plate, hit switch or statue ID is on or off"),
    fm("gate", "test", "gate ID open|shut", &[], "gate 50 open", "gate ID is all the way open or shut"),
    fm("facing", "test", "facing ID DEGREES", &[fd("DEGREES", "whole", "degrees round from its line's facing").range(0.0, 359.0)], "facing 49 90", "statue ID has finished a turn facing DEGREES"),
    fm("petpet", "test", "petpet none|any|KIND", &[fd("KIND", "word", "a kind of petpet").of(&PET_WORDS)], "petpet any", "which petpet the hero has"),
    fm("players", "test", "players OP N", &[], "players >= 2", "how many play in the world (1 alone, 2 to 4 in co-op)"),
    fm("best", "test", "best NAME OP N", &[fd("N", "whole", "a number (may be below 0)")], "best snaps > 10", "the best this world keeps for value NAME (0 while none is kept)"),
    fm("best beaten", "test", "best NAME beaten", &[], "best snaps beaten", "value NAME is now above the best kept for it (above 0 while none is kept)"),
    fm("hits", "test", "hits PIECE OP N", &[fd("PIECE", "id", "an added model, character, item or scenery")], "hits 3 >= 2", "how many times the hero's blows have hit the piece and its copies this visit (this build's own)"),
    fm("spawned", "test", "spawned ID|all OP N", &[fd("ID", "id", "an added thing or effect a spawn copies")], "spawned 3 >= 2", "how many copies of piece ID stand now (all: every thing spawned; this build's own)"),
];

const QUEST_NAME: Field = fd("NAME", "text", "a quest's name");
const ANIM_FIELDS: [Field; 2] = [fd("ANIM", "word", "an animation's number, or a name an animname line gives it"), ANIM_NUMBER];

/// Every action, in an event's `do`, a node's `do`, or an if (`read_action` reads no other first word).
pub const ACTION_FORMS: &[Form] = &[
    fm("text", "text", "text \"WORDS\"", &[], "text \"Hello {money}\"", "a text box ({NAME} shows a value; {money}, {hp}, {maxhp}, {time}, {clock}, {players} the game's)"),
    fm("say", "text", "say \"WHO\" \"WORDS\"", &[], "say \"Wymond\" \"Hello\"", "a text box with a speaker"),
    fm("line", "text", "line PACK N", &[fd("N", "whole", "the line of disc world PACK's own text (--level-catalog line PACK)")], "line 909 0", "a line of a disc world's own text"),
    fm("message", "text", "message \"WORDS\" [SECONDS]|off", &[fd("SECONDS", "number", "how long it shows").range(MESSAGE_SECONDS_RANGE.0 as f64, MESSAGE_SECONDS_RANGE.1 as f64).or(MESSAGE_SECONDS as f64)], "message \"Fight!\" 3", "words on the screen, near the top (off: takes them away)"),
    fm("prompt", "text", "prompt BUTTON \"WORDS\" [SECONDS]|off", &[fd("BUTTON", "word", "the HUD's prompt place").of(&PROMPT_BUTTONS), fd("WORDS", "text", "at most 40 letters"), fd("SECONDS", "number", "how long (left out: until off)").range(PROMPT_SECONDS_RANGE.0 as f64, PROMPT_SECONDS_RANGE.1 as f64)], "prompt l1 \"Guard\" 10", "words beside a button's icon in the HUD"),
    fm("bar", "text", "bar ID [\"NAME\"]|off", &[fd("NAME", "text", "the name over it (left out: the character's own)")], "bar 4 \"Big Gelert\"", "the boss health bar for added character or boss ID (off: takes it away)"),
    fm("show", "thing", "show ID", &[], "show 1", "shows an added model, character, item or boss; turns a lamp on"),
    fm("hide", "thing", "hide ID", &[], "hide 1", "hides it; turns a lamp off"),
    fm("flag", "value", "flag N on|off", &[fd("N", "whole", "one of the game's story flags").range(0.0, 742.0)], "flag 300 on", "a story flag"),
    fm("set", "value", "set NAME N", &[fd("N", "whole", "a number (may be below 0)")], "set gong 1", "sets a value"),
    fm("add", "value", "add NAME N", &[fd("N", "whole", "a number (may be below 0)")], "add gong 1", "adds to a value"),
    fm("random", "value", "random NAME MIN MAX", &[fd("MIN", "whole", "the least it may be (may be below 0)"), fd("MAX", "whole", "the most it may be")], "random gap 1 6", "sets a value to a whole number from MIN to MAX, at random"),
    fm("best", "value", "best NAME", &[], "best snaps", "keeps value NAME as this world's best for it when above the best kept (saved with the game)"),
    fm("give", "hero", "give ITEM N", &[], "give 12 1", "gives the hero N of an item"),
    fm("take", "hero", "take ITEM N", &[], "take 12 1", "takes N of an item"),
    fm("money", "hero", "money N", &[fd("N", "whole", "NeoPoints (below 0 takes)")], "money 50", "gives or takes NeoPoints"),
    fm("heal", "hero", "heal", &[], "heal", "fills the hero's health and magic"),
    fm("heal hp", "hero", "heal N", &[fd("N", "whole", "HP back").range(1.0, HAZARD_HURT_MOST as f64)], "heal 10", "gives N HP back"),
    fm("hurt", "hero", "hurt N [knock KNOCK] [from ID]", &[fd("N", "whole", "HP it takes").range(1.0, HAZARD_HURT_MOST as f64), fd("KNOCK", "number", "how far he is pushed").range(HAZARD_KNOCKS.0 as f64, HAZARD_KNOCKS.1 as f64)], "hurt 2 knock 1 from 7", "the hero takes N HP as a hazard's hit takes it"),
    fm("status", "hero", "status STATUS [SECONDS]", &[fd("STATUS", "word", "the status").of(&STATUS_WORDS), fd("SECONDS", "whole", "seconds (0 ends it; left out: its own)").range(0.0, STATUS_SECONDS_MOST as f64)], "status poison 30", "gives the hero a status"),
    fm("kill", "hero", "kill", &[], "kill", "the hero dies at once"),
    fm("switch", "hero", "switch tor|roberta [effects] [fade]", &[], "switch roberta effects fade", "asks the game to switch to that hero"),
    fm("swap", "hero", "swap tor|roberta|free|locked", &[], "swap free", "the swap mode"),
    fm("equip", "hero", "equip MOTE|none [armour|shield|weapon] [tor|roberta]", &[], "equip 165 shield", "puts a Mote into a hero's Mote word"),
    fm("charge", "hero", "charge MOTE|armour|shield|weapon N", &[fd("N", "whole", "how much (below 0 uses it)").range(-(CHARGE_MOST as f64), CHARGE_MOST as f64)], "charge weapon 50", "a Mote's charge goes up by N"),
    fm("control", "hero", "control off|on", &[], "control off", "the player can't move the hero, or can again"),
    fm("checkpoint", "hero", "checkpoint POINT", &[], "checkpoint 7", "where a deadly hazard with no point brings him back"),
    fm("drop", "hero", "drop POINT", &[], "drop 7", "the hero is put on point POINT and falls from there"),
    fm("quest", "quest", "quest \"NAME\" \"WORDS\"", &[QUEST_NAME], "quest \"Errand\" \"Find the key\"", "starts a quest or changes its words (no quest line)"),
    fm("done", "quest", "done \"NAME\"", &[QUEST_NAME], "done \"Errand\"", "ends a quest"),
    fm("step", "quest", "step \"NAME\" N|next", &[QUEST_NAME, fd("N", "whole", "the step").range(0.0, QUEST_STEPS as f64 + 1.0)], "step \"The Lost Key\" next", "a quest line's quest goes to step N, or its next"),
    fm("wait", "flow", "wait SECONDS", &[fd("SECONDS", "number", "seconds").least(0.0)], "wait 1.5", "the next action waits"),
    fm("if", "flow", "if TEST [and TEST ...]", &[], "if money > 1 and chance 50", "the actions up to its end (or else) run only when all the tests hold"),
    fm("else", "flow", "else", &[], "else", "in an if: the actions after it run when the tests don't hold"),
    fm("end", "flow", "end", &[], "end", "ends an if, repeat, meanwhile or choose"),
    fm("repeat", "flow", "repeat N", &[fd("N", "whole", "how many times").range(1.0, REPEAT_MOST as f64)], "repeat 3", "the actions up to its end run N times"),
    fm("meanwhile", "flow", "meanwhile", &[], "meanwhile", "the actions up to its end run on their own beside the rest"),
    fm("choose", "flow", "choose", &[], "choose", "one of its parts (split by or, up to its end), picked at random, runs"),
    fm("or", "flow", "or", &[], "or", "in a choose: where one part ends and the next begins"),
    fm("pick", "flow", "pick LIST", &[fd("LIST", "id", "a list line's id")], "pick 70", "list LIST picks one of its pieces again, at random: actions and tests naming the list mean it"),
    fm("timer", "flow", "timer NAME SECONDS [repeat]|off", &[fd("SECONDS", "number", "seconds").least(0.0)], "timer bell 30 repeat", "starts timer NAME (its timer events run when it runs out), or stops it"),
    fm("counter", "flow", "counter NAME \"LABEL\" [of N] [score|lives]|off", &[], "counter coins \"Coins\" of 10", "shows value NAME at the top of the quest list (score: big at the top of the screen; lives: as the hero's lives, at the top left)"),
    fm("warp", "travel", "warp PACK ENTRY", &[fd("ENTRY", "whole", "the disc world's entry (--level-catalog entry)")], "warp 909 0", "to a disc world's entry; ends the actions"),
    fm("go", "travel", "go PACK POINT", &[], "go 91001 2", "to a point of a world; to another world it ends the actions"),
    fm("exit", "travel", "exit PACK POINT", &[], "exit 91001 2", "the way a door goes, with its fades"),
    fm("landdoor", "travel", "landdoor N", &[fd("N", "whole", "the land's own door")], "landdoor 2", "takes the land's own door N (a world on a land)"),
    fm("credits", "travel", "credits", &[], "credits", "the game's credits roll; put it last"),
    fm("save", "travel", "save", &[], "save", "the save screen"),
    fm("fight", "travel", "fight ID", &[], "fight 20", "boss fight ID starts now; ends the actions"),
    fm("camera", "camera", "camera CAMERA [look [ID]]", &[], "camera 19 look", "the view cuts to a camera (look: it keeps the hero, or ID, in the middle)"),
    fm("camera off", "camera", "camera off", &[], "camera off", "back to the hero's camera"),
    fm("glide", "camera", "glide CAMERA SECONDS", &[], "glide 19 2", "the view moves to a camera"),
    fm("ride", "camera", "ride PATH SECONDS [up UP] [look [ID]]", &[fd("UP", "number", "how high above the path").or(RIDE_UP as f64)], "ride 8 4 up 3 look", "the camera rides along a path"),
    fm("track", "camera", "track CAMERA SECONDS CAMERA [SECONDS CAMERA ...] [look [ID]]", &[fd("SECONDS", "number", "seconds a step takes").range(0.1, 600.0)], "track 19 2 19 look 4", "the view goes through cameras keyed by hand"),
    fm("fade", "camera", "fade out|in [SECONDS] [white|black|rgb R G B] [wait]", &[fd("SECONDS", "number", "seconds").range(FADE_SECONDS.0 as f64, FADE_SECONDS.1 as f64).or(FADE_DEFAULT as f64)], "fade out 1 white wait", "the screen fades out to a colour, or in from it"),
    fm("letterbox", "camera", "letterbox on|off [SECONDS] [wait]", &[fd("SECONDS", "number", "seconds").range(FADE_SECONDS.0 as f64, FADE_SECONDS.1 as f64).or(FADE_DEFAULT as f64)], "letterbox on 0.5 wait", "the cinema bars come or go"),
    fm("shake", "camera", "shake SECONDS [STRENGTH]", &[fd("SECONDS", "number", "seconds").range(SHAKE_SECONDS.0 as f64, SHAKE_SECONDS.1 as f64), fd("STRENGTH", "number", "how hard").range(SHAKE_STRENGTH.0 as f64, SHAKE_STRENGTH.1 as f64).or(1.0)], "shake 1.5 2", "the camera shakes"),
    fm("movie", "camera", "movie N", &[fd("N", "whole", "one of the disc's movies (--level-catalog movie)").range(0.0, (MOVIES - 1) as f64)], "movie 1", "plays a movie"),
    fm("walk", "character", "walk CHARACTER|hero POINT [wait]", &[], "walk 4 7 wait", "an added character, or the hero, walks to a point"),
    fm("place", "character", "place CHARACTER POINT", &[], "place 4 7", "an added character is put on a point"),
    fm("home", "character", "home CHARACTER [wait]", &[], "home 4 wait", "an added character goes back to its own place and ways"),
    fm("face", "character", "face WHO WHOM", &[fd("WHO", "word", "an added character's id, or hero"), fd("WHOM", "word", "an added thing's id, or hero")], "face 4 hero", "the first turns to face the second"),
    fm("anim", "character", "anim CHARACTER|hero ANIM [loop] [wait]", &ANIM_FIELDS, "anim 4 5 loop", "a character, or the hero, plays its own animation"),
    fm("anim stop", "character", "anim CHARACTER|hero stop", &[], "anim hero stop", "stops a looping animation"),
    fm("sound", "sound", "sound CUE [POINT] [bank BANK]", &[], "sound 3 7", "a sound effect, once (from a point: fainter further off)"),
    fm("sound loop", "sound", "sound CUE [POINT] [bank BANK] loop|stop", &[], "sound 3 7 bank 405 loop", "a looping sound starts, or stops"),
    fm("music", "sound", "music KEY|off|back", &[], "music 1207", "the music changes for the visit (back: the world's own)"),
    fm("sting", "sound", "sting N", &[fd("N", "whole", "one of the game's stingers").range(0.0, (STINGS - 1) as f64)], "sting 3", "a short jingle"),
    fm("haze", "world", "haze off|PACK|R G B STRENGTH [depth DEPTH] [tint R G B STRENGTH]", &[], "haze 120 130 140 0.5", "the world's haze changes for the visit"),
    fm("move", "world", "move ID POINT [SECONDS] [wait]", &[fd("SECONDS", "number", "seconds (0: at once)").least(0.0).or(1.0)], "move 1 7 1.5 wait", "an added model or effect moves to a point's place and turn"),
    fm("break", "world", "break ID", &[], "break 15", "added breakable ID breaks"),
    fm("shop", "world", "shop ID [off]", &[], "shop 30 off", "a shop opens, or shuts"),
    fm("spawn", "world", "spawn ID [off]", &[], "spawn 29", "a spawner starts, or stops; an added thing's or effect's id: a copy of it comes where it stands, for good"),
    fm("spawn copy", "world", "spawn ID [at X Y Z|at PIECE|at hero] [for SECONDS] [as LIST] [fall|bounce|chase|flee|follow WAY ...] [speed SPEED]", &[fd("ID", "id", "the added model, character, item, scenery or effect copied"), fd("PIECE", "id", "where a point, an added thing, a copy or an effect stands (left out: where piece ID stands)"), fd("SECONDS", "number", "how long it stays (left out: until a despawn)").range(SPAWN_SECONDS.0 as f64, SPAWN_SECONDS.1 as f64), fd("LIST", "id", "a list line's id: the copy is one of its pieces while it stands, and its pick"), fd("WAY", "id", "a path piece's id, or points' ids (at most 64)"), fd("SPEED", "number", "units a second (fall 15, bounce 10, follow 3, chase 4, flee 5 if left out)").range(MOVE_SPEEDS.0 as f64, MOVE_SPEEDS.1 as f64)], "spawn 3 at 0 12 8 for 5 fall", "a copy of an added thing or effect comes, for a time, moving by a rule: falls, bounces, follows a path, chases the hero or runs from him (this build's own)"),
    fm("despawn", "world", "despawn ID|all", &[fd("ID", "id", "a copy (the piece copied in a gone, pickup or defeat event's actions), or an added thing or effect: every copy of it")], "despawn all", "things spawned go: one, a piece's copies, or all (this build's own)"),
    fm("hazard", "world", "hazard ID [off]", &[], "hazard 31 off", "a hazard works, or stops"),
    fm("effect", "world", "effect ID start|stop", &[], "effect 33 start", "an effect starts, or stops"),
    fm("clock", "world", "clock up [LIMIT]|down LIMIT|stop|go|off", &[fd("LIMIT", "whole", "seconds")], "clock up 600", "the game's HUD clock"),
    fm("clock colour", "world", "clock colour R G B", &[], "clock colour 200 40 40", "the HUD clock's colour (128 its own)"),
    fm("game", "world", "game ID start|stop", &[], "game 35 start", "a minigame starts, or stops"),
    fm("mode", "world", "mode ID on|off", &[], "mode 56 on", "mode piece ID takes over the camera and controls (another mode on ends first), or gives them back"),
    fm("mode win", "world", "mode ID win|lose", &[], "mode 56 win", "mode piece ID, while on, ends won or lost: its best kept, its prizes given, its end screen up with a retry (this build's own)"),
    fm("map", "world", "map [WORLD] ID", &[fd("WORLD", "world", "one of the user's worlds (left out: this one)"), fd("ID", "id", "the dig site whose map is given")], "map 14", "a dig site's map is given"),
    fm("block", "puzzle", "block ID home|off|on|to POINT", &[], "block 46 to 7", "a block goes back, out of play, into play, or to a point"),
    fm("gate", "puzzle", "gate ID open|shut|toggle [wait]", &[], "gate 50 open wait", "a gate opens, shuts or goes the other way"),
    fm("flip", "puzzle", "flip ID [on|off|toggle]", &[], "flip 47 off", "a plate or hit switch is set on, off, or flipped"),
    fm("turn", "puzzle", "turn ID [by DEGREES|to DEGREES] [wait]", &[], "turn 49 by 90 wait", "a statue turns its step, DEGREES more, or to face DEGREES"),
    fm("react", "puzzle", "react ID [wait]", &[], "react 51 wait", "a reaction is set off"),
    fm("mover", "puzzle", "mover ID start|stop|back [wait]", &[], "mover 45 back wait", "a mover runs on, stops, or goes back"),
    fm("animate", "puzzle", "animate ID|object N play|loop [SPEED] [wait]", &[fd("N", "whole", "the world's own placed object"), fd("SPEED", "number", "its pace (not 0; below 0 backwards)").range(-ANIM_SPEED_MOST as f64, ANIM_SPEED_MOST as f64).or(1.0)], "animate 1 play 2 wait", "an added model's (or placed object's) own clip plays once, or round and round"),
    fm("animate time", "puzzle", "animate ID|object N time SECONDS", &[fd("N", "whole", "the world's own placed object")], "animate object 12 time 1.5", "holds its clip SECONDS in"),
    fm("animate stop", "puzzle", "animate ID|object N stop|first|last", &[fd("N", "whole", "the world's own placed object")], "animate 1 stop", "stops its clip, or puts it at its first or last pose"),
];

/// The lines of a campaign file (campaign.rs reads no other first word).
pub const CAMPAIGN_FORMS: &[Form] = &[
    fm("name", "campaign", "name \"NAME\"", &[], "name \"The Reed Tales\"", "shown on the title"),
    fm("world", "campaign", "world N", &[fd("N", "world", "one of the user's worlds").range(91_000.0, 91_999.0)], "world 91001", "one of its worlds (one line each)"),
    fm("start", "campaign", "start N [point P]", &[fd("N", "world", "the world the new game begins in").range(91_000.0, 91_999.0), fd("P", "id", "a point of it (left out: its start)")], "start 91000 point 2", "where the new game begins"),
    fm("startpoint", "campaign", "startpoint K", &[fd("K", "whole", "the game's own start index").range(0.0, 8.0)], "startpoint 2", "the story flags and items of the chapters before it"),
    fm("act", "campaign", "act N", &[fd("N", "whole", "the game's act start").range(1.0, 4.0)], "act 2", "the act's hero, kit and story flag"),
    fm("kit", "campaign", "kit on|off", &[], "kit off", "off: without the new game's kit"),
    fm("flag", "campaign", "flag N on|off", &[fd("N", "whole", "a story flag").range(0.0, 65_535.0)], "flag 300 on", "a story flag"),
    fm("value", "campaign", "value NAME N", &[], "value chapter 1", "a value"),
    fm("item", "campaign", "item ITEM [COUNT]", &[fd("COUNT", "whole", "how many").range(1.0, 99.0).or(1.0)], "item 12 3", "items the game starts with"),
    fm("money", "campaign", "money N", &[fd("N", "whole", "NeoPoints added").range(0.0, 9_999_999.0)], "money 500", "NeoPoints"),
    fm("credits", "campaign", "credits before|after|only", &[], "credits before", "the campaign's credit lines roll before the game's (the default), after, or in their place"),
    fm("credit", "campaign", "credit [title|heading] \"TEXT\"", &[], "credit title \"The Reed Tales\"", "a line of the campaign's credits"),
];

/// The forms whose first word is `w`.
pub fn forms_with<'a>(table: &'a [Form], w: &'a str) -> impl Iterator<Item = &'a Form> + 'a {
    table.iter().filter(move |f| f.word() == w)
}

/// Whether a table has a form starting with `w`.
pub fn has_form(table: &[Form], w: &str) -> bool {
    table.iter().any(|f| f.word() == w)
}

/// The first words of a table, each once, in order, joined as a list ("a, b or c").
pub fn form_words(table: &[Form]) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for f in table {
        if !seen.contains(&f.word()) {
            seen.push(f.word());
        }
    }
    match seen.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        Some((last, _)) => last.to_string(),
        None => String::new(),
    }
}

/// A field of a form as its syntax uses it: whether it may be left out (it first comes inside `[ ]`) and whether it
/// is written in quotes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UsedField {
    pub field: Field,
    pub optional: bool,
    pub quoted: bool,
}

/// A form's fields in the order its syntax first names them, and its literal words (after its first), each once; an
/// error names a field no table describes.
pub fn form_parts(form: &Form) -> Result<(Vec<UsedField>, Vec<&'static str>), String> {
    let s: &'static str = form.syntax;
    // Its words, each with how deep in [ ] it stands; `[`, `]`, spaces and `|` part them.
    let mut tokens: Vec<(&'static str, usize)> = Vec::new();
    let (mut depth, mut start) = (0usize, None);
    for (i, c) in s.char_indices() {
        if matches!(c, '[' | ']' | ' ' | '|') {
            if let Some(b) = start.take() {
                tokens.push((&s[b..i], depth));
            }
            match c {
                '[' => depth += 1,
                ']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(b) = start {
        tokens.push((&s[b..], depth));
    }
    let (mut fields, mut words): (Vec<UsedField>, Vec<&'static str>) = (Vec::new(), Vec::new());
    for &(token, depth) in tokens.iter().skip(1) {
        let token = token.trim_end_matches("...");
        let quoted = token.len() >= 2 && token.starts_with('"') && token.ends_with('"');
        let bare = token.trim_matches('"');
        if bare.is_empty() || bare == ";" {
            continue;
        }
        let upper = bare.starts_with(|c: char| c.is_ascii_uppercase()) && bare.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if !upper {
            if !words.contains(&bare) {
                words.push(bare);
            }
            continue;
        }
        if fields.iter().any(|f| f.field.name == bare) {
            continue;
        }
        let field = form.fields.iter().chain(COMMON_FIELDS).find(|f| f.name == bare && (!quoted || f.ty == "text")).copied();
        let field = match (field, quoted) {
            (Some(f), _) => f,
            (None, true) => fd(bare, "text", "words in quotes"),
            (None, false) => return Err(format!("{}: no field {bare}", form.name)),
        };
        fields.push(UsedField { field, optional: depth > 0, quoted });
    }
    Ok((fields, words))
}

/// The words that start a piece's line (`KIND ID ...`).
pub const PIECE_WORDS: &[&str] = &["add", "solid", "event", "point", "path", "savepoint", "door", "chest", "breakable", "hill", "water", "camera", "cut", "boss", "lamp", "hazezone", "lightzone", "fall", "paint", "talk", "spawner", "shop", "hazard", "plants", "effect", "musiczone", "wheel", "trial", "find", "targets", "delivery", "ladder", "climbwall", "ledge", "grabline", "anchor", "mover", "block", "plate", "hitswitch", "statue", "gate", "reaction", "dig", "quest", "book", "sign", "mapicon", "shrine", "mode", "list"];

/// A problem `check` finds in a level's file: an error (the line can't be read, or the level won't work as written)
/// or a warning (it works, but likely not as meant).
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub line: usize,
    pub error: bool,
    pub message: String,
}

/// The line each piece's id is given on (the first, when an id is given twice).
pub fn piece_lines(text: &str) -> BTreeMap<u32, usize> {
    let mut at = BTreeMap::new();
    for (i, raw) in text.lines().enumerate() {
        let mut w = raw.split_whitespace();
        if let (Some(kind), Some(Ok(id))) = (w.next(), w.next().map(str::parse::<u32>)) {
            if PIECE_WORDS.contains(&kind) {
                at.entry(id).or_insert(i + 1);
            }
        }
    }
    at
}

/// The short word for a piece's kind, as its line starts (an added thing by what it is).
pub fn piece_word(p: &Piece) -> &'static str {
    match p {
        Piece::Added(a) => match a.thing {
            Thing::Model { .. } => "model",
            Thing::Character { .. } => "character",
            Thing::Item { .. } => "item",
            Thing::Scenery { .. } | Thing::SceneryNear { .. } => "scenery",
        },
        Piece::Solid(x) if x.invisible => "wall",
        Piece::Solid(x) => match x.shape {
            Shape::Ramp => "ramp",
            Shape::Cylinder => "cylinder",
            Shape::Steps => "steps",
            Shape::Box => "box",
        },
        Piece::Event(_) => "event",
        Piece::Point(_) => "point",
        Piece::Path(_) => "path",
        Piece::Save(_) => "savepoint",
        Piece::Door(_) => "door",
        Piece::Chest(_) => "chest",
        Piece::Breakable(_) => "breakable",
        Piece::Hill(_) => "hill",
        Piece::Water(_) => "water",
        Piece::Camera(_) => "camera",
        Piece::Cut(_) => "cut",
        Piece::Boss(_) => "boss",
        Piece::Lamp(_) => "lamp",
        Piece::HazeZone(_) => "hazezone",
        Piece::LightZone(_) => "lightzone",
        Piece::Fall(_) => "fall",
        Piece::Paint(_) => "paint",
        Piece::Talk(_) => "talk",
        Piece::Spawner(_) => "spawner",
        Piece::Shop(_) => "shop",
        Piece::Hazard(_) => "hazard",
        Piece::Plants(_) => "plants",
        Piece::Effect(_) => "effect",
        Piece::Game(g) => g.kind.word(),
        Piece::Dig(_) => "dig",
        Piece::MusicZone(_) => "musiczone",
        Piece::Climb(x) => x.kind.word(),
        Piece::Mover(_) => "mover",
        Piece::Quest(_) => "quest",
        Piece::Book(_) => "book",
        Piece::Sign(_) => "sign",
        Piece::MapIcon(_) => "mapicon",
        Piece::Puzzle(x) => x.kind.word(),
        Piece::Mode(_) => "mode",
        Piece::List(_) => "list",
    }
}

/// The kind of piece the editor's Layers show or hide at once (docs/EDITOR-ROADMAP.md part 43): an added thing by what
/// it is, every solid as one, the rest by their line's word.
pub fn layer_word(p: &Piece) -> &'static str {
    match p {
        Piece::Solid(_) => "solid",
        _ => piece_word(p),
    }
}

/// Reads a level's file as `Edits::parse` does, then looks at what it says: an id given twice; each id an event,
/// a door, deep water or a character names being a piece of the right kind; quests and values tested or finished
/// that no event starts or sets; events with nothing to do; a user's world with no start, places off its floor and
/// hills in a disc world. `pack` is the world the file is for (`go` and doors to it name its points), `user_world`
/// whether it is one of the user's. What only the disc knows (its worlds, lines, characters, items, chests) is
/// for the app to check.
/// Part 104's settings in one file: `interior` and `join` are a user's world's; a world joined at its edges is a flat
/// one that isn't an interior, joined to another; an interior has a door out. (`neopets-app`'s check looks at the
/// other worlds: that a joined world joins back, that a way out leads to a world that isn't an interior.)
fn house_problems(text: &str, edits: &Edits, pack: u32, user_world: bool, out: &mut Vec<Problem>) {
    let Some(level) = edits.level.as_ref() else { return };
    let line_of = |word: &str| text.lines().position(|l| l.trim_start() == word || l.trim_start().starts_with(&format!("{word} "))).map_or(1, |k| k + 1);
    let mut err = |line: usize, message: String| out.push(Problem { line, error: true, message });
    if !user_world {
        if level.interior {
            err(line_of("interior"), "interior is a setting of the user's own worlds: a world of the disc is an interior or not as the game made it".into());
        }
        if !level.joins.is_empty() {
            err(line_of("join"), "join is a setting of the user's own worlds: the disc's worlds have their own neighbours".into());
        }
        return;
    }
    for (edge, &w) in &level.joins {
        let line = text
            .lines()
            .position(|l| {
                let v: Vec<&str> = l.split_whitespace().collect();
                v.len() == 3 && v[0] == "join" && v[1] == w.to_string() && v[2] == edge.word()
            })
            .map_or(1, |k| k + 1);
        if w == pack {
            err(line, format!("the world's {} edge joins the world itself", edge.word()));
        } else if level.base.is_some() {
            err(line, "a world on a disc world's land has no edges to join (join is for the user's flat worlds, whose floors end 600 from their middle)".into());
        } else if level.interior {
            err(line, "an interior has no edges to join: join its outside world instead".into());
        }
    }
    if level.interior {
        let out_door = edits.pieces.values().any(|p| matches!(p, Piece::Door(d) if matches!(d.to, Action::Go { pack: p, .. } if p != pack) || matches!(d.to, Action::LandDoor { .. })));
        if !out_door {
            out.push(Problem { line: line_of("interior"), error: false, message: "no door of this interior goes to another world, so the hero can't leave it: add door ID go OUTSIDE POINT exit at its way out (--level-interior makes one)".into() });
        }
    }
}

pub fn check(text: &str, pack: u32, user_world: bool) -> (Edits, Vec<Problem>) {
    let (edits, mut out) = check_inner(text, pack, user_world);
    talk_named(&edits, &mut out);
    // Animation names are the hero's or an added character's.
    for (who, name) in edits.anim_names.keys() {
        let Some(id) = *who else { continue };
        if !matches!(edits.pieces.get(&id), Some(Piece::Added(a)) if matches!(a.thing, Thing::Character { .. })) {
            let line = text.lines().position(|l| l.trim_start().starts_with(&format!("animname {id} {name} "))).map_or(1, |k| k + 1);
            out.push(Problem { line, error: true, message: format!("animname {id} {name} names an animation of piece {id}, which isn't an added character (animname is for the hero or an added character)") });
        }
    }
    group_problems(text, &edits, &mut out);
    house_problems(text, &edits, pack, user_world, &mut out);
    // Part 102: the land's script switched off in parts only where it is kept.
    if let Some(level) = edits.level.as_ref().filter(|l| !l.keep_script && !l.script_off.is_empty()) {
        let line = text.lines().position(|l| l.trim_start().starts_with("script ")).map_or(1, |k| k + 1);
        let fix = match level.base {
            Some(b) => format!("write base {b} script to keep the land's script"),
            None => "a world built on a disc world's land and keeping its script (base PACK script) has a script to switch off".to_string(),
        };
        out.push(Problem { line, error: true, message: format!("this world doesn't keep its land's script, so it has none of it to switch off: {fix}") });
    }
    // A world built on a disc world's land (`base PACK`).
    if let Some(b) = edits.level.as_ref().and_then(|l| l.base) {
        if !user_world {
            out.push(Problem { line: 1, error: true, message: format!("only one of the user's worlds is built on a disc world's land (base {b}); this is a world of the disc") });
        }
    } else {
        // Part 59: a land's own doors are a world's on that land.
        let lines = piece_lines(text);
        let land = |a: &Action| matches!(a, Action::LandDoor { .. });
        for (&id, p) in &edits.pieces {
            let uses = match p {
                Piece::Door(d) => land(&d.to),
                Piece::Event(e) => e.actions.iter().any(land),
                Piece::Talk(t) => t.nodes.values().any(|n| n.actions.iter().any(land)),
                _ => false,
            };
            if uses {
                out.push(Problem { line: lines.get(&id).copied().unwrap_or(1), error: true, message: format!("{id} takes the land's door, but this world isn't built on a disc world's land (base PACK)") });
            }
        }
    }
    // Part 52: the world's sun and ambient light and a disc world's sky are a user's world's settings.
    if !user_world {
        for word in ["sun", "ambient"] {
            if let Some(k) = text.lines().position(|l| l.trim_start().starts_with(&format!("{word} "))) {
                out.push(Problem { line: k + 1, error: false, message: format!("{word} is a setting of the user's own worlds: in a world of the disc it does nothing (a lightzone over the place lights it)") });
            }
        }
        if let Some(p) = edits.level.as_ref().and_then(|l| sky_world(l.sky)) {
            let line = text.lines().position(|l| l.trim_start().starts_with("sky ")).map_or(1, |k| k + 1);
            out.push(Problem { line, error: false, message: format!("sky {p} is a setting of the user's own worlds: in a world of the disc it does nothing") });
        }
    }
    // Sculpted ground: only a flat world of the user's has it.
    if edits.terrain.is_some() {
        let line = text.lines().position(|l| l.trim_start().starts_with("terrain ")).map_or(1, |k| k + 1);
        if !user_world {
            out.push(Problem { line, error: false, message: "the terrain is in a world of the disc; only the user's own worlds' floor is sculpted (it is kept but not made)".into() });
        } else if let Some(b) = edits.level.as_ref().and_then(|l| l.base) {
            out.push(Problem { line, error: false, message: format!("the world is built on world {b}'s land, which has its own ground: the terrain is kept but not made") });
        }
    }
    out.sort_by_key(|p| (p.line, !p.error));
    (edits, out)
}

/// The editor's groups (part 43): a piece or a group in a group that isn't there, and groups inside each other. They
/// are warnings: the game never reads them, and the editor shows those at the top.
fn group_problems(text: &str, edits: &Edits, out: &mut Vec<Problem>) {
    let line_of = |word: &str, id: u32| text.lines().position(|l| l.trim_start().starts_with(&format!("{word} {id} "))).map_or(1, |k| k + 1);
    let marked = edits.groups.iter().map(|(g, x)| ("group", *g, x.mark)).chain(edits.marks.iter().map(|(id, m)| ("editor", *id, *m)));
    for (word, id, m) in marked {
        let Some(g) = m.group else { continue };
        let what = if word == "group" { format!("group {id}") } else { format!("piece {id}") };
        if !edits.groups.contains_key(&g) {
            out.push(Problem { line: line_of(word, id), error: false, message: format!("{what} is in group {g}, but there is no group {g} (the editor shows it at the top; add: group {g} \"Name\")") });
        } else if word == "group" && edits.in_group(id).is_none() {
            out.push(Problem { line: line_of(word, id), error: false, message: format!("group {id} is in group {g}, which is inside group {id}: groups can't hold each other (the editor shows it at the top)") });
        }
    }
}

/// A talk's problems found by its stand-in event (`check_inner`) named as the talk's.
fn talk_named(edits: &Edits, out: &mut [Problem]) {
    for (&id, p) in &edits.pieces {
        if matches!(p, Piece::Talk(_)) {
            let (from, to) = (format!("event {id} "), format!("talk {id} "));
            for q in out.iter_mut().filter(|q| q.message.starts_with(&from)) {
                q.message = q.message.replacen(&from, &to, 1);
            }
        }
    }
}

/// Whether statue `id` can come to face `degrees` from its line's facing: its start and a whole number of its steps
/// make it, or an event turns it to or by a number of degrees (true for a piece that isn't a statue: the checker says
/// that).
fn statue_faces(edits: &Edits, id: u32, degrees: f32) -> bool {
    let Some(Piece::Puzzle(Puzzle { kind: PuzzleKind::Statue { start, step }, .. })) = edits.pieces.get(&id) else { return true };
    let turned = edits.pieces.values().any(|p| match p {
        Piece::Event(e) => e.actions.iter().any(|a| matches!(a, Action::Turn { id: t, degrees: Some(_), .. } if *t == id)),
        Piece::Talk(t) => t.nodes.values().flat_map(|n| &n.actions).any(|a| matches!(a, Action::Turn { id: t, degrees: Some(_), .. } if *t == id)),
        _ => false,
    });
    turned
        || (0..720).any(|k| {
            let r = (start + k as f32 * step - degrees).rem_euclid(360.0);
            !(0.01..=359.99).contains(&r)
        })
}

/// A puzzle piece's problems (part 53), each an error (true) or a warning.
fn puzzle_problems(edits: &Edits, events: &[(u32, &Event)], id: u32, x: &Puzzle) -> Vec<(bool, String)> {
    let kind = |t: u32| edits.pieces.get(&t).map(piece_word);
    let is = |t: u32, want: &[&str]| kind(t).is_some_and(|k| want.contains(&k));
    let what = |t: u32| kind(t).map_or_else(|| format!("there is no piece {t}"), |k| format!("piece {t} is {} {k}", if k.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }));
    let word = x.kind.word();
    let mut out = Vec::new();
    for t in [x.model, x.other].into_iter().flatten() {
        if matches!(x.kind, PuzzleKind::Reaction { .. }) {
            if !is(t, &["model"]) {
                out.push((true, format!("reaction {id} plays the clip of {t}, but {} (idle and react name added disc models)", what(t))));
            }
        } else if !is(t, &["model", "scenery"]) {
            out.push((true, format!("{word} {id}'s look is {t}, but {} (model and on name an added model or scenery)", what(t))));
        }
    }
    match &x.kind {
        PuzzleKind::Gate { by, .. } => {
            for &b in by {
                if !is(b, &["plate", "hitswitch", "statue"]) {
                    out.push((true, format!("gate {id} is opened by {b}, but {} (by names plates, hit switches and statues)", what(b))));
                }
            }
            let acted = events.iter().flat_map(|(_, e)| &e.actions).any(|a| matches!(a, Action::Gate { id: t, .. } | Action::Mover { id: t, .. } if *t == id));
            if by.is_empty() && !acted {
                out.push((false, format!("gate {id} has no switches (by ID ...) and no event opens or shuts it, so it never moves (an action gate {id} open opens it)")));
            }
        }
        PuzzleKind::Plate { by: Press::Blocks, .. } if !edits.pieces.values().any(|p| matches!(p, Piece::Puzzle(Puzzle { kind: PuzzleKind::Block { .. }, .. }))) => {
            out.push((false, format!("plate {id} is pressed only by blocks, and the level has no block (add one: block ID at X Y Z)")));
        }
        PuzzleKind::Statue { .. } if !statue_faces(edits, id, 0.0) => {
            out.push((false, format!("statue {id} never faces as its line puts it (its start and a whole number of its steps never make a whole turn), so it is never on")));
        }
        _ => {}
    }
    out
}

/// Whether event `e`'s tests or actions name piece `id` (part 88: a list's use).
fn list_named(e: &Event, id: u32) -> bool {
    let mut found = false;
    for a in &e.actions {
        crate::prefab::action_ids(&mut a.clone(), &mut |x| found |= *x == id);
    }
    for t in &e.tests {
        crate::prefab::test_ids(&mut t.clone(), &mut |x| found |= *x == id);
    }
    found
}

fn check_inner(text: &str, pack: u32, user_world: bool) -> (Edits, Vec<Problem>) {
    let based = user_world && Edits::parse(text).0.level.as_ref().is_some_and(|l| l.base.is_some());
    let (edits, errors) = Edits::parse(text);
    // An id given twice is said below, with the line it was first given on.
    let mut out: Vec<Problem> = errors.into_iter().filter(|e| !e.message.ends_with("is used twice")).map(|e| Problem { line: e.line, error: true, message: e.message }).collect();
    let lines = piece_lines(text);
    let line_of = |id: u32| lines.get(&id).copied().unwrap_or(0);
    let mut seen = BTreeMap::new();
    for (i, raw) in text.lines().enumerate() {
        let mut w = raw.split_whitespace();
        if let (Some(kind), Some(Ok(id))) = (w.next(), w.next().map(str::parse::<u32>)) {
            if PIECE_WORDS.contains(&kind) {
                if let Some(first) = seen.insert(id, i + 1) {
                    out.push(Problem { line: i + 1, error: true, message: format!("id {id} is already used on line {first}; each piece needs its own id (this line is left out)") });
                }
            }
        }
    }
    let err = |out: &mut Vec<Problem>, id: u32, message: String| out.push(Problem { line: line_of(id), error: true, message });
    let warn = |out: &mut Vec<Problem>, id: u32, message: String| out.push(Problem { line: line_of(id), error: false, message });
    let kind = |id: u32| edits.pieces.get(&id).map(piece_word);
    // Part 88: a list stands for its pieces (an action or test naming it means its pick): it is of a kind when each of
    // them is.
    let is = |id: u32, want: &[&str]| match edits.pieces.get(&id) {
        Some(Piece::List(l)) if !want.contains(&"list") => l.members.iter().all(|&m| kind(m).is_some_and(|k| want.contains(&k))),
        _ => kind(id).is_some_and(|k| want.contains(&k)),
    };
    let what = |id: u32| {
        kind(id).map_or_else(|| format!("there is no piece {id}"), |k| format!("piece {id} is {} {k}", if k.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }))
    };
    // A talk's nodes' actions are checked as an event's (and the problems named as the talk's, below); its owner as a
    // talk event's.
    let talk_events: Vec<(u32, Event)> = edits
        .pieces
        .iter()
        .filter_map(|(&id, p)| match p {
            Piece::Talk(t) => Some((
                id,
                Event {
                    trigger: match &t.who {
                        TalkWho::Added(c) => Trigger::Talk(*c),
                        TalkWho::Town(n) => Trigger::Town(n.clone()),
                    },
                    shape: Shape::Box,
                    place: t.place,
                    once: t.once,
                    tests: t.tests.clone(),
                    actions: t.nodes.values().flat_map(|n| n.actions.iter().cloned()).collect(),
                },
            )),
            _ => None,
        })
        .collect();
    let talk_ids: std::collections::BTreeSet<u32> = talk_events.iter().map(|(id, _)| *id).collect();
    for (&id, p) in &edits.pieces {
        let Piece::Talk(t) = p else { continue };
        if t.nodes.is_empty() {
            out.push(Problem { line: line_of(id), error: false, message: format!("talk {id} has no nodes, so it says nothing (add: node {id} 1 \"Name\" \"Hello!\")") });
            continue;
        }
        let goes = |n: &Node| -> Vec<u32> {
            match &n.next {
                NodeNext::End => Vec::new(),
                NodeNext::Then(m) => vec![*m],
                NodeNext::Ask(c) => c.iter().map(|x| x.1).collect(),
            }
        };
        for (n, node) in &t.nodes {
            for m in goes(node) {
                if m != 0 && !t.nodes.contains_key(&m) {
                    out.push(Problem { line: line_of(id), error: true, message: format!("node {n} of talk {id} goes to node {m}, which talk {id} doesn't have (0 ends the talk)") });
                }
            }
        }
        // The nodes no path from the first reaches.
        let first = *t.nodes.keys().next().unwrap_or(&1);
        let mut reached = std::collections::BTreeSet::from([first]);
        let mut todo = vec![first];
        while let Some(n) = todo.pop() {
            for m in t.nodes.get(&n).map(goes).unwrap_or_default() {
                if m != 0 && t.nodes.contains_key(&m) && reached.insert(m) {
                    todo.push(m);
                }
            }
        }
        let lost: Vec<String> = t.nodes.keys().filter(|n| !reached.contains(n)).map(|n| n.to_string()).collect();
        if !lost.is_empty() {
            out.push(Problem { line: line_of(id), error: false, message: format!("talk {id}'s nodes {} are never reached from its first node {first}", lost.join(", ")) });
        }
    }
    // Quests started and values set or added anywhere.
    let events: Vec<(u32, &Event)> =
        edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(e) = p { Some((id, e)) } else { None }).chain(talk_events.iter().map(|(id, e)| (*id, e))).collect();
    let started: std::collections::BTreeSet<&str> = events
        .iter()
        .flat_map(|(_, e)| &e.actions)
        .filter_map(|a| match a {
            Action::Quest { name, .. } | Action::Step { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    // The level's quests made of steps (part 49), by name (the first of a name).
    let mut quests: BTreeMap<&str, (u32, &UserQuest)> = BTreeMap::new();
    for (&id, p) in &edits.pieces {
        if let Piece::Quest(q) = p {
            quests.entry(q.name.as_str()).or_insert((id, q));
        }
    }
    let set: std::collections::BTreeSet<&str> = events
        .iter()
        .flat_map(|(_, e)| &e.actions)
        .filter_map(|a| if let Action::Set { name, .. } | Action::Add { name, .. } | Action::Random { name, .. } = a { Some(name.as_str()) } else { None })
        .collect();
    // Part 88: the values whose bests are kept, and those that run out (an `out` event's).
    let bests: std::collections::BTreeSet<&str> = events.iter().flat_map(|(_, e)| &e.actions).filter_map(|a| if let Action::Best(name) = a { Some(name.as_str()) } else { None }).collect();
    let outs: std::collections::BTreeSet<&str> = events.iter().filter_map(|(_, e)| if let Trigger::Out(n) = &e.trigger { Some(n.as_str()) } else { None }).collect();
    // Part 89: the pieces a spawn copies for a time (a list's pieces with it), and the level's own pieces' ids, which
    // stay below the copies'.
    let mut timed: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    let mut copied: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for a in events.iter().flat_map(|(_, e)| &e.actions) {
        let (t, time) = match a {
            Action::SpawnCopy(x) => (x.id, x.seconds.is_some()),
            Action::Spawn { id: t, on: true } => (*t, false),
            _ => continue,
        };
        let all: Vec<u32> = match edits.pieces.get(&t) {
            Some(Piece::List(l)) => l.members.clone(),
            _ => vec![t],
        };
        if time {
            timed.extend(all.iter().copied());
        }
        copied.extend(all);
    }
    for &id in edits.pieces.keys().filter(|&&id| crate::spawned::is_copy(id)) {
        err(&mut out, id, format!("id {id} is in the spawned things' ids ({} and up): give the piece an id below it", crate::spawned::SPAWNED_FIRST));
    }
    // Part 88: only actions and tests follow a list's pick; a trigger, or another piece, names a piece itself.
    for (&id, p) in edits.pieces.iter().filter(|(_, p)| !matches!(p, Piece::List(_))) {
        let mut p = p.clone();
        match &mut p {
            Piece::Event(e) => {
                e.tests.clear();
                e.actions.clear();
                // Part 90: a touch and a hit may name a list (any of its pieces).
                if matches!(e.trigger, Trigger::Touch { .. } | Trigger::HitPiece { .. }) {
                    e.trigger = Trigger::Enter;
                }
            }
            Piece::Talk(t) => {
                t.tests.clear();
                t.nodes.values_mut().for_each(|n| n.actions.clear());
            }
            _ => {}
        }
        let mut named = Vec::new();
        crate::prefab::refs(&mut p, &mut |r| {
            if let crate::prefab::Ref::Id(x) = r {
                if kind(*x) == Some("list") && !named.contains(x) {
                    named.push(*x);
                }
            }
        });
        for l in named {
            err(&mut out, id, format!("{} {id} names list {l}, but only actions and tests follow a list's pick (name one of its pieces)", piece_word(&p)));
        }
    }
    let point_ok = |p: u32, n: u32| p != pack || n == 0 || is(n, &["point"]);
    let timers: std::collections::BTreeSet<&str> =
        events.iter().flat_map(|(_, e)| &e.actions).filter_map(|a| if let Action::Timer { name, seconds: Some(_), .. } = a { Some(name.as_str()) } else { None }).collect();
    // Part 45: the things the movers carry, each by the first mover that names it.
    let mut carried: BTreeMap<u32, u32> = BTreeMap::new();
    for (&id, p) in &edits.pieces {
        if let Piece::Mover(m) = p {
            for &t in &m.things {
                carried.entry(t).or_insert(id);
            }
        }
    }
    let mut quest_names: BTreeMap<&str, u32> = BTreeMap::new();
    for (&id, p) in &edits.pieces {
        let Piece::Quest(q) = p else { continue };
        let name = q.name.as_str();
        if let Some(first) = quest_names.insert(name, id) {
            err(&mut out, id, format!("quest {id} has the name of quest {first} (\"{name}\"): each quest needs a name of its own"));
        }
        if q.steps.is_empty() {
            warn(&mut out, id, format!("quest {id} has no steps, so the journal shows only its name (add: step {id} 1 \"What to do\")"));
        }
        if !started.contains(name) {
            warn(&mut out, id, format!("quest {id} (\"{name}\") is never started (an action step \"{name}\" 1 starts it)"));
        }
        for (n, s) in &q.steps {
            // Part 124: a step done in another world points to a piece of that world (`--level-quest campaign` checks
            // it there).
            let far = s.world.is_some_and(|w| w != pack);
            if s.world == Some(pack) {
                warn(&mut out, id, format!("step {n} of quest {id} says in {pack}, which is this world (leave in out)"));
            }
            match s.marker {
                _ if far => {}
                Some(m) if !edits.pieces.contains_key(&m) => err(&mut out, id, format!("step {n} of quest {id} points to {m}, but there is no piece {m} (marker names a point or another piece of this level)")),
                Some(m) if is(m, &["quest"]) => err(&mut out, id, format!("step {n} of quest {id} points to quest {m}, which has no place in the world (marker names a point or another piece of this level)")),
                _ => {}
            }
            if s.text.trim().is_empty() {
                warn(&mut out, id, format!("step {n} of quest {id} has no words, so the journal shows none for it"));
            }
            for v in s.text.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|(v, _)| v) {
                if value_name_ok(v) && !set.contains(v) && !TEXT_NAMES.contains(&v) {
                    warn(&mut out, id, format!("step {n} of quest {id} shows {{{v}}}, a value no event sets (it shows 0)"));
                }
            }
        }
    }
    for (id, e) in &events {
        let id = *id;
        match e.trigger {
            Trigger::Talk(t) if !is(t, &["character"]) => {
                err(&mut out, id, format!("event {id} waits for character {t}, but {} (talk and defeat name an added character)", what(t)))
            }
            Trigger::Defeat(t) if !is(t, &["character", "boss"]) => {
                err(&mut out, id, format!("event {id} waits for character {t}, but {} (talk and defeat name an added character; defeat also a boss)", what(t)))
            }
            Trigger::Pickup(t) if !is(t, &["item"]) => err(&mut out, id, format!("event {id} waits for item {t} to be picked up, but {} (pickup names an added item)", what(t))),
            Trigger::Locked(t) if !is(t, &["chest"]) => err(&mut out, id, format!("event {id} waits for chest {t} to be locked, but {} (locked names an added chest)", what(t))),
            Trigger::Broken(t) if !is(t, &["breakable"]) => err(&mut out, id, format!("event {id} waits for breakable {t} to break, but {} (broken names an added breakable)", what(t))),
            Trigger::Cleared { id: t, .. } if !is(t, &["spawner"]) => err(&mut out, id, format!("event {id} waits for spawner {t}'s wave, but {} (cleared names a spawner)", what(t))),
            Trigger::Cleared { id: t, wave: Some(w) } if matches!(edits.pieces.get(&t), Some(Piece::Spawner(x)) if w > x.waves) => {
                warn(&mut out, id, format!("event {id} waits for wave {w} of spawner {t}, which has only {} (waves N on its line)", match edits.pieces.get(&t) { Some(Piece::Spawner(x)) => x.waves, _ => 0 }))
            }
            // Part 58: `cleared ID` runs at each wave's end, so a quest it moves on moves on after the first wave.
            Trigger::Cleared { id: t, wave: None }
                if matches!(edits.pieces.get(&t), Some(Piece::Spawner(x)) if x.waves > 1) && e.actions.iter().any(|a| matches!(a, Action::Step { .. } | Action::Done(_))) =>
            {
                let n = match edits.pieces.get(&t) {
                    Some(Piece::Spawner(x)) => x.waves,
                    _ => 0,
                };
                warn(&mut out, id, format!("event {id} moves a quest on at the end of each of spawner {t}'s {n} waves (cleared {t} runs after every wave); for the end of the fight write cleared {t} {n}"))
            }
            Trigger::Bought(Some(t)) if !is(t, &["shop"]) && !matches!(edits.pieces.get(&t), Some(Piece::Added(a)) if a.sale.is_some()) => {
                if is(t, &["item"]) {
                    err(&mut out, id, format!("event {id} waits for item {t} to be bought, but it has no price (price P on its line), so it is picked up, not bought"))
                } else {
                    err(&mut out, id, format!("event {id} waits for {t} to be bought, but {} (bought names an added item for sale or a shop)", what(t)))
                }
            }
            Trigger::Switched { id: t, .. } if !is(t, &["plate", "hitswitch", "statue", "gate", "reaction"]) => {
                err(&mut out, id, format!("event {id} waits for {t} to be switched, but {} (switched names a plate, hit switch, statue, gate or reaction)", what(t)))
            }
            Trigger::Used { item: Some(t), .. } if is_mote(t) => {
                warn(&mut out, id, format!("event {id} waits for Mote {t} to be used, but a Mote is never used (it is equipped), so it never runs"))
            }
            Trigger::Locked(t) if !matches!(edits.pieces.get(&t), Some(Piece::Chest(c)) if c.key > 0) => {
                warn(&mut out, id, format!("event {id} waits for chest {t} to be locked, but the chest has no key (add `key ITEM` to its line)"))
            }
            Trigger::Timer(ref n) if !timers.contains(n.as_str()) => {
                warn(&mut out, id, format!("event {id} waits for timer {n}, which no event starts (an action timer {n} SECONDS starts it)"))
            }
            Trigger::Button { mode: Some(t), .. } if !is(t, &["mode"]) => {
                err(&mut out, id, format!("event {id} counts its button only while mode {t} is on, but {} (a button's mode names a mode line)", what(t)))
            }
            // Part 89: a copy's time runs out only when a spawn gives it one.
            Trigger::Gone(t) if !is(t, &SPAWNABLE) => {
                err(&mut out, id, format!("event {id} waits for a copy of {t} to go, but {} (gone names an added thing or effect a spawn copies)", what(t)))
            }
            // Part 90: a touch's pieces have a place in play; a hit's are added things.
            Trigger::Touch { a, b, .. } if [a, b].iter().filter_map(|s| s.piece()).any(|t| !is(t, &TOUCHABLE)) => {
                let t = [a, b].iter().filter_map(|s| s.piece()).find(|&t| !is(t, &TOUCHABLE)).unwrap_or(0);
                err(&mut out, id, format!("event {id} waits for {t} to touch, but {} (a touch names the hero, an added thing, effect, point or block, or a list of them)", what(t)))
            }
            Trigger::HitPiece { id: t, .. } if !is(t, &HITTABLE) => {
                err(&mut out, id, format!("event {id} counts the hits on {t}, but {} (hit names an added model, character, item or scenery, or a list of them)", what(t)))
            }
            Trigger::Gone(t) if !timed.contains(&t) => {
                warn(&mut out, id, format!("event {id} waits for a copy of {t} to go when its time runs out, but no spawn of {t} gives it a time (spawn {t} for SECONDS)"))
            }
            // Part 88: a value that runs out has to be set first.
            Trigger::Out(ref n) if !set.contains(n.as_str()) => {
                warn(&mut out, id, format!("event {id} waits for value {n} to run out, but no event sets it (it stays 0, so it never runs out: set {n} 3 first)"))
            }
            Trigger::Town(ref n) if user_world => warn(&mut out, id, format!("event {id} waits for a talk with the townsfolk \"{n}\", but your own worlds have no townsfolk (talk town is for the disc's worlds)")),
            _ => {}
        }
        if e.actions.is_empty() && !talk_ids.contains(&id) {
            warn(&mut out, id, format!("event {id} has no actions (add some after \"do\")"));
        }
        if e.trigger == (Trigger::Died { spare: true }) && !e.actions.iter().any(|a| matches!(a, Action::Heal | Action::HealBy(_))) {
            warn(&mut out, id, format!("event {id} spares the hero (died spare) but doesn't heal him, so he stands at 0 HP (add heal)"));
        }
        if e.trigger.has_area() && e.place.size.iter().any(|v| *v <= 0.01) {
            err(&mut out, id, format!("event {id}'s area has no size (give it \"size W H D\")"));
        }
        // Its blocks (part 35): each `if`, `repeat`, `meanwhile` and `choose` closed by its own `end`, an `else` only in
        // an `if`, an `or` only in a `choose` (part 88).
        let mut open: Vec<(&str, bool)> = Vec::new();
        for a in &e.actions {
            match a {
                Action::If(_) => open.push(("if", false)),
                Action::Repeat(_) => open.push(("repeat", false)),
                Action::Meanwhile => open.push(("meanwhile", false)),
                Action::Choose => open.push(("choose", false)),
                Action::Or => match open.last_mut() {
                    Some(("choose", parts)) => *parts = true,
                    _ => err(&mut out, id, format!("event {id} has an or that isn't in a choose (choose; ...; or; ...; end)")),
                },
                Action::Else => match open.last_mut() {
                    Some(("if", other)) if !*other => *other = true,
                    Some(("if", _)) => err(&mut out, id, format!("event {id}'s if has two elses (one if has one else, before its end)")),
                    _ => err(&mut out, id, format!("event {id} has an else that isn't in an if (if TEST; ...; else; ...; end)")),
                },
                Action::End => match open.pop() {
                    None => err(&mut out, id, format!("event {id} has an end that closes nothing (an end closes an if, repeat, meanwhile or choose)")),
                    Some(("choose", false)) => warn(&mut out, id, format!("event {id}'s choose has one part, so it always runs it (split its parts with or)")),
                    _ => {}
                },
                _ => {}
            }
        }
        for (w, _) in &open {
            warn(&mut out, id, format!("event {id}'s {w} has no end, so it runs to the end of the actions (add end)"));
        }
        if let Trigger::Enters(t) = e.trigger {
            if !is(t, &["character"]) {
                err(&mut out, id, format!("event {id} waits for character {t} to come into its area, but {} (enters names an added character)", what(t)));
            }
        }
        if let Trigger::Won(t) | Trigger::Lost(t) = e.trigger {
            if !is(t, &GAME_WORDS) && !is(t, &["boss"]) {
                err(&mut out, id, format!("event {id} waits for game {t} to end, but {} (won and lost name a wheel, trial, find, targets, delivery or shrine line, or a boss)", what(t)));
            }
        }
        if let Trigger::Dug(t) = e.trigger {
            if !is(t, &["dig"]) {
                err(&mut out, id, format!("event {id} waits for dig site {t} to be dug, but {} (dug names a dig line)", what(t)));
            }
        }
        // Part 54: only wild petpets of kinds 0, 1, 3, 6 and 7 join (SPEC-0047 G1).
        if let Trigger::Petpet(Some(k)) = e.trigger {
            if !PET_KINDS.contains(&k) {
                warn(&mut out, id, format!("event {id} waits for a kind {k} petpet to join, but none ever does (a hero's petpet is kind 0, 1, 3, 6 or 7)"));
            }
        }
        if matches!(e.trigger, Trigger::Area | Trigger::When | Trigger::Enters(_)) && e.tests.iter().any(|t| matches!(t, Test::Chance(_))) {
            warn(&mut out, id, format!("event {id}'s chance is rolled again each tick it waits, so it runs soon anyway (roll it once with if chance N among its actions)"));
        }
        let inner = e.actions.iter().flat_map(|a| if let Action::If(t) = a { t.as_slice() } else { &[] });
        for t in e.tests.iter().chain(inner) {
            match t {
                Test::Near { id: t, .. } if !is(*t, &["point", "model", "character", "item", "block"]) => {
                    err(&mut out, id, format!("event {id} tests how near the hero is to {t}, but {} (near names a point, a block or an added model, character or item)", what(*t)))
                }
                // Part 53.
                Test::Switch { id: t, .. } if !is(*t, &["plate", "hitswitch", "statue"]) => {
                    err(&mut out, id, format!("event {id} tests switch {t}, but {} (switch names a plate, hit switch or statue)", what(*t)))
                }
                Test::Gate { id: t, .. } if !is(*t, &["gate"]) => err(&mut out, id, format!("event {id} tests gate {t}, but {} (gate names a gate line)", what(*t))),
                Test::Facing { id: t, .. } if !is(*t, &["statue"]) => err(&mut out, id, format!("event {id} tests which way {t} faces, but {} (facing names a statue)", what(*t))),
                Test::Facing { id: t, degrees } if !statue_faces(&edits, *t, *degrees as f32) => {
                    warn(&mut out, id, format!("event {id} tests whether statue {t} faces {degrees}, which its start and steps never make it face (Square turns it only its step at a time)"))
                }
                Test::Quest { name, .. } if !started.contains(name.as_str()) => {
                    warn(&mut out, id, format!("event {id} tests quest \"{name}\", which no event starts (an action quest \"{name}\" \"...\" starts it)"))
                }
                Test::Step { name, .. } if !started.contains(name.as_str()) => {
                    warn(&mut out, id, format!("event {id} tests the step of quest \"{name}\", which no event starts (an action step \"{name}\" 1 starts it)"))
                }
                Test::Value { name, .. } if !set.contains(name.as_str()) => {
                    warn(&mut out, id, format!("event {id} tests value {name}, which no event sets or adds to (it stays 0)"))
                }
                Test::Alive { id: t, .. } if !is(*t, &["spawner", "character"]) => {
                    err(&mut out, id, format!("event {id} counts the standing enemies of {t}, but {} (alive names a spawner or an added character)", what(*t)))
                }
                Test::Hp { id: t, .. } if !is(*t, &["character"]) => err(&mut out, id, format!("event {id} tests the health of {t}, but {} (hp names an added character)", what(*t))),
                Test::Score { id: t, .. } if !is(*t, &GAME_WORDS) => {
                    err(&mut out, id, format!("event {id} tests the score of {t}, but {} (score names a wheel, trial, find, targets, delivery or shrine line)", what(*t)))
                }
                Test::Dig { id: t, .. } if !is(*t, &["dig"]) => err(&mut out, id, format!("event {id} tests dig site {t}, but {} (dig names a dig line)", what(*t))),
                Test::Petpet(Some(k)) if *k != PET_ANY && !PET_KINDS.contains(k) => {
                    warn(&mut out, id, format!("event {id} tests for a kind {k} petpet, but the hero never has one (a hero's petpet is kind 0, 1, 3, 6 or 7), so it never holds"))
                }
                // Part 89: copies of an added thing or effect.
                Test::Spawned { id: Some(t), .. } if !is(*t, &SPAWNABLE) => {
                    err(&mut out, id, format!("event {id} counts the copies of {t}, but {} (spawned names an added thing or effect a spawn copies, or all)", what(*t)))
                }
                Test::Hits { id: t, .. } if !is(*t, &HITTABLE) => {
                    err(&mut out, id, format!("event {id} counts the hits on {t}, but {} (hits names an added model, character, item or scenery)", what(*t)))
                }
                // Part 88: a best nothing keeps stays 0.
                Test::Best { name, .. } if !bests.contains(name.as_str()) => {
                    warn(&mut out, id, format!("event {id} tests the best of value {name}, but no event keeps it (best {name}), so it stays 0"))
                }
                // Part 57: 1 to 4 play.
                Test::Players { op, n } if !(1..=4).any(|k| op.holds(k, *n)) => {
                    warn(&mut out, id, format!("event {id} tests players {} {n}, which never holds (1 to 4 play)", op.word()))
                }
                _ => {}
            }
        }
        for a in &e.actions {
            match a {
                Action::Set { name, .. } | Action::Add { name, .. } if TEXT_NAMES.contains(&name.as_str()) => warn(
                    &mut out,
                    id,
                    format!("event {id} sets value {name}, but {{{name}}} in a text shows the game's own number, not this value (name it something else to show it)"),
                ),
                Action::Show(t) | Action::Hide(t) if !is(*t, &["model", "character", "item", "boss", "lamp"]) => {
                    err(&mut out, id, format!("event {id} shows or hides {t}, but {} (show and hide name an added model, character, item or boss, or turn a lamp on or off)", what(*t)))
                }
                Action::Fight(t) if !is(*t, &["boss"]) => err(&mut out, id, format!("event {id} starts boss fight {t}, but {} (fight names a boss line)", what(*t))),
                Action::Walk { who: Some(t), .. } | Action::Place { id: t, .. } | Action::Face { who: Some(t), .. } | Action::Face { at: Some(t), .. } if !is(*t, &["character"]) => {
                    err(&mut out, id, format!("event {id} moves or turns {t}, but {} (walk, place and face name an added character or hero)", what(*t)))
                }
                Action::Home { who: t, .. } if !is(*t, &["character"]) => {
                    err(&mut out, id, format!("event {id} sends {t} home, but {} (home names an added character)", what(*t)))
                }
                Action::Anim { who: Some(t), .. } if !is(*t, &["character"]) => {
                    err(&mut out, id, format!("event {id} animates {t}, but {} (anim names an added character or hero)", what(*t)))
                }
                Action::Anim { who, anim: Clip::Named(n), .. } if !edits.anim_names.contains_key(&(*who, n.clone())) => err(
                    &mut out,
                    id,
                    format!("event {id} plays the animation called {n} of {}, but nothing gives it that name (animname {} {n} NUMBER)", who.map_or("the hero".to_string(), |w| w.to_string()), who_text(*who)),
                ),
                Action::Camera { at: Some(t), .. } | Action::Ride { at: Some(t), .. } | Action::Track { at: Some(t), .. } if !is(*t, &["model", "character"]) => {
                    err(&mut out, id, format!("event {id}'s camera looks at {t}, but {} (look names an added model or character, or nothing for the hero)", what(*t)))
                }
                Action::Track { keys, .. } if keys.iter().any(|(_, c)| !is(*c, &["camera"])) => {
                    let c = keys.iter().map(|(_, c)| *c).find(|c| !is(*c, &["camera"])).unwrap_or(0);
                    err(&mut out, id, format!("event {id}'s track goes through camera {c}, but {} (add a camera line: camera {c} at X Y Z turn YAW PITCH 0)", what(c)))
                }
                Action::Move { id: t, .. } if !is(*t, &["model", "effect"]) => {
                    err(&mut out, id, format!("event {id} moves {t}, but {} (move names an added model or an effect; characters walk)", what(*t)))
                }
                Action::Effect { id: t, .. } if !is(*t, &["effect"]) => err(&mut out, id, format!("event {id} starts or stops effect {t}, but {} (effect names an effect line)", what(*t))),
                // Part 45: an added model's own clip (or the disc world's placed object's); a mover.
                Action::Animate { id: t, object: false, .. } if !is(*t, &["model"]) => {
                    err(&mut out, id, format!("event {id} animates {t}, but {} (animate names an added disc model, or object N for this world's own placed object N)", what(*t)))
                }
                Action::Animate { id: t, object: true, .. } if user_world && !based => {
                    err(&mut out, id, format!("event {id} animates placed object {t}, but your own world has no placed objects of the disc (animate names an added model here)"))
                }
                Action::Mover { id: t, .. } if !is(*t, &["mover"]) => err(&mut out, id, format!("event {id} starts, stops or sends back mover {t}, but {} (mover names a mover line)", what(*t))),
                Action::Mover { id: t, wait: true, .. } if matches!(edits.pieces.get(t), Some(Piece::Mover(m)) if m.wraps()) => {
                    warn(&mut out, id, format!("event {id} waits for mover {t}, which goes round and never gets to an end (the next actions don't wait)"))
                }
                // Part 53: the puzzle pieces.
                Action::Block { id: t, .. } if !is(*t, &["block"]) => err(&mut out, id, format!("event {id} moves block {t}, but {} (block names a block line)", what(*t))),
                Action::Block { go: BlockDo::To(p), .. } if !is(*p, &["point"]) => {
                    err(&mut out, id, format!("event {id} puts a block on point {p}, but {} (add a point line: point {p} at X Y Z)", what(*p)))
                }
                Action::Gate { id: t, .. } if !is(*t, &["gate"]) => err(&mut out, id, format!("event {id} opens or shuts gate {t}, but {} (gate names a gate line)", what(*t))),
                Action::Flip { id: t, .. } if !is(*t, &["plate", "hitswitch"]) => {
                    err(&mut out, id, format!("event {id} flips {t}, but {} (flip names a plate or hit switch; turn turns a statue)", what(*t)))
                }
                Action::Turn { id: t, .. } if !is(*t, &["statue"]) => err(&mut out, id, format!("event {id} turns {t}, but {} (turn names a statue)", what(*t))),
                Action::React { id: t, .. } if !is(*t, &["reaction"]) => err(&mut out, id, format!("event {id} sets off {t}, but {} (react names a reaction line)", what(*t))),
                Action::Walk { point, .. } | Action::Place { point, .. } | Action::Move { point, .. } if !is(*point, &["point"]) => {
                    err(&mut out, id, format!("event {id} sends someone to point {point}, but {} (add a point line: point {point} at X Y Z turn YAW 0 0)", what(*point)))
                }
                Action::Move { id: t, .. } if carried.contains_key(t) => {
                    warn(&mut out, id, format!("event {id} moves {t}, which mover {} carries: the mover puts it back on its way each tick", carried[t]))
                }
                Action::Sound { at: Some(point), .. } | Action::Loop { at: Some(point), .. } if !is(*point, &["point"]) => {
                    err(&mut out, id, format!("event {id} plays or stops a sound at point {point}, but {} (add a point line: point {point} at X Y Z turn YAW 0 0)", what(*point)))
                }
                Action::Ride { path, .. } if !is(*path, &["path"]) => {
                    err(&mut out, id, format!("event {id} rides along path {path}, but {} (add a path)", what(*path)))
                }
                Action::Break(t) if !is(*t, &["breakable"]) => {
                    err(&mut out, id, format!("event {id} breaks {t}, but {} (break names an added breakable)", what(*t)))
                }
                // Part 89: a bare spawn of an added thing or effect copies it where it stands; off stops a spawner only.
                Action::Spawn { id: t, on: true } if !is(*t, &["spawner"]) && !is(*t, &SPAWNABLE) => {
                    err(&mut out, id, format!("event {id} starts spawner {t} or spawns a copy of it, but {} (spawn names a spawner, or an added model, character, item, scenery or effect to copy)", what(*t)))
                }
                Action::Spawn { id: t, on: false } if !is(*t, &["spawner"]) => {
                    err(&mut out, id, format!("event {id} stops spawner {t}, but {} (spawn ... off stops a spawner; despawn {t} takes copies away)", what(*t)))
                }
                Action::SpawnCopy(x) if !is(x.id, &SPAWNABLE) => {
                    err(&mut out, id, format!("event {id} spawns a copy of {}, but {} (spawn copies an added model, character, item, scenery or effect)", x.id, what(x.id)))
                }
                Action::SpawnCopy(SpawnCopy { at: Some(SpawnAt::Piece(p)), .. }) if !is(*p, &SPAWN_PLACES) => {
                    err(&mut out, id, format!("event {id} spawns a thing at {p}, but {} (at names a point, an added thing or an effect; or give X Y Z or hero)", what(*p)))
                }
                Action::SpawnCopy(SpawnCopy { list: Some(l), .. }) if kind(*l) != Some("list") => {
                    err(&mut out, id, format!("event {id} puts what it spawns in list {l}, but {} (as names a list line)", what(*l)))
                }
                Action::SpawnCopy(SpawnCopy { moves: Some(Moves { rule: MoveRule::Follow(way), .. }), .. }) if !(way.len() == 1 && is(way[0], &["path"])) && !way.iter().all(|p| is(*p, &["point"])) => {
                    err(&mut out, id, format!("event {id}'s spawn follows {}, but follow names one path, or points", way.iter().map(|p| what(*p)).collect::<Vec<_>>().join("; ")))
                }
                Action::Despawn(Some(t)) if !is(*t, &SPAWNABLE) => {
                    err(&mut out, id, format!("event {id} takes away the copies of {t}, but {} (despawn names an added thing or effect a spawn copies, or all)", what(*t)))
                }
                Action::Shop { id: t, .. } if !is(*t, &["shop"]) => err(&mut out, id, format!("event {id} opens or shuts shop {t}, but {} (shop names a shop line)", what(*t))),
                Action::Hazard { id: t, .. } if !is(*t, &["hazard"]) => err(&mut out, id, format!("event {id} switches hazard {t}, but {} (hazard names a hazard line)", what(*t))),
                Action::Mode { id: t, .. } if !is(*t, &["mode"]) => err(&mut out, id, format!("event {id} turns mode {t} on or off, but {} (mode names a mode line)", what(*t))),
                Action::Finish { id: t, .. } if !is(*t, &["mode"]) => err(&mut out, id, format!("event {id} ends mode {t} won or lost, but {} (mode names a mode line)", what(*t))),
                // Part 88: a pick names a list; a best is of a value something sets.
                Action::Pick(t) if kind(*t) != Some("list") => err(&mut out, id, format!("event {id} picks from {t}, but {} (pick names a list line)", what(*t))),
                Action::Best(name) if !set.contains(name.as_str()) => {
                    warn(&mut out, id, format!("event {id} keeps the best of value {name}, which no event sets or adds to (it stays 0)"))
                }
                Action::Game { id: t, .. } if !is(*t, &GAME_WORDS) => {
                    err(&mut out, id, format!("event {id} starts or stops game {t}, but {} (game names a wheel, trial, find, targets, delivery or shrine line)", what(*t)))
                }
                Action::Map { world, dig } if world.is_none_or(|w| w == pack) && !is(*dig, &["dig"]) => {
                    err(&mut out, id, format!("event {id} gives the map of dig site {dig}, but {} (map names a dig line)", what(*dig)))
                }
                Action::Bar { id: Some(t), .. } if !is(*t, &["character", "boss"]) => {
                    err(&mut out, id, format!("event {id} shows the monster bar for {t}, but {} (bar names an added character or a boss)", what(*t)))
                }
                Action::Bar { name: Some(n), .. } if n.chars().count() > 31 => warn(&mut out, id, format!("event {id}'s bar name has {} letters; the game's bar shows the first 31", n.chars().count())),
                Action::Checkpoint(p) | Action::Drop(p) if !is(*p, &["point"]) => {
                    err(&mut out, id, format!("event {id} puts the hero's start or fall at point {p}, but {} (add a point line: point {p} at X Y Z turn YAW 0 0)", what(*p)))
                }
                Action::Hurt { from: Some(t), .. } if !edits.pieces.contains_key(t) => err(&mut out, id, format!("event {id} pushes the hero away from {t}, but {}", what(*t))),
                Action::Hurt { n: 0, knock, .. } if *knock > 0.0 => warn(&mut out, id, format!("event {id}'s hurt 0 pushes nothing: the game's knockback comes only with some damage (hurt 1 or more)")),
                Action::Camera { id: c, .. } | Action::Glide { id: c, .. } if !is(*c, &["camera"]) => {
                    err(&mut out, id, format!("event {id} uses camera {c}, but {} (add a camera line: camera {c} at X Y Z turn YAW PITCH 0)", what(*c)))
                }
                Action::Done(name) if !started.contains(name.as_str()) => {
                    warn(&mut out, id, format!("event {id} finishes quest \"{name}\", which no event starts"))
                }
                Action::Step { name, .. } if !quests.contains_key(name.as_str()) => warn(
                    &mut out,
                    id,
                    format!("event {id} moves quest \"{name}\" on a step, but no quest line of this level gives it steps (fine if another of the user's levels has its quest line; else add: quest ID \"{name}\" and its step lines)"),
                ),
                Action::Step { name, to: Some(n) } if quests.get(name.as_str()).is_some_and(|(_, q)| !q.steps.contains_key(n) && *n < q.done_step()) => {
                    let q = quests[name.as_str()].0;
                    warn(&mut out, id, format!("event {id} puts quest \"{name}\" on step {n}, but quest {q} has no step {n} (step \"{name}\" next goes on to the next)"))
                }
                Action::Go { pack: p, point } | Action::Exit { pack: p, point } if !point_ok(*p, *point) => {
                    err(&mut out, id, format!("event {id} goes to point {point} of this world, but {}", what(*point)))
                }
                Action::Text(t) | Action::Say { text: t, .. } | Action::Quest { text: t, .. } | Action::Message { text: Some(t), .. } | Action::Prompt { text: Some(t), .. } => {
                    for name in t.split('{').skip(1).filter_map(|r| r.split_once('}')).map(|(n, _)| n) {
                        if value_name_ok(name) && !set.contains(name) && !TEXT_NAMES.contains(&name) {
                            warn(&mut out, id, format!("event {id}'s text shows {{{name}}}, a value no event sets (it shows 0)"));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    // Part 47: a new game is in swap mode 0 (Tor only) until the story opens it, so a switch to Roberta then refuses.
    if let Some((id, _)) = events.iter().find(|(_, e)| e.actions.iter().any(|a| matches!(a, Action::Switch { hero: 1, .. }))) {
        if !events.iter().any(|(_, e)| e.actions.iter().any(|a| matches!(a, Action::Swap(_)))) {
            warn(&mut out, *id, format!("event {id} switches to Roberta, but no event sets the swap mode: in a game before Act 2 the mode keeps Tor and refuses it (swap free first)"));
        }
    }
    for (&id, p) in &edits.pieces {
        match p {
            Piece::Added(a) => {
                // A Treasure Map gives the map of the dig that names it (part 48).
                if a.thing == (Thing::Item { id: TREASURE_MAP }) && !edits.pieces.values().any(|p| matches!(p, Piece::Dig(d) if d.map == Some(id))) {
                    warn(&mut out, id, format!("item {id} is a Treasure Map, but no dig names it (map {id} on a dig line), so picking it up gives nothing"));
                }
                if let Some(w) = a.walks {
                    if !is(w, &["path"]) {
                        err(&mut out, id, format!("{id} walks path {w}, but {}", what(w)));
                    }
                    if !matches!(a.thing, Thing::Character { .. }) {
                        err(&mut out, id, format!("{id} isn't a character, so it can't walk a path"));
                    }
                }
            }
            Piece::Door(d) => match d.to {
                Action::Go { pack: p, point } if !point_ok(p, point) => err(&mut out, id, format!("door {id} goes to point {point} of this world, but {}", what(point))),
                _ => {}
            },
            Piece::Chest(c) => {
                if let ChestShot::Cameras(a, b) = c.shot {
                    for k in std::iter::once(a).chain(b).filter(|&k| !is(k, &["camera"])) {
                        err(&mut out, id, format!("chest {id} cuts to camera {k}, but {} (add a camera line, or write camera own or camera off)", what(k)));
                    }
                }
            }
            // A dig site (part 48): its map an added item (the game's Treasure Map), and something that gives the map.
            Piece::Dig(d) => {
                match d.map {
                    Some(m) if !is(m, &["item"]) => err(&mut out, id, format!("dig {id}'s map names {m}, but {} (map names an added item, a Treasure Map: add {m} item 175)", what(m))),
                    Some(m) if !matches!(edits.pieces.get(&m), Some(Piece::Added(Added { thing: Thing::Item { id: TREASURE_MAP }, .. }))) => {
                        warn(&mut out, id, format!("dig {id}'s map is added item {m}, which isn't the game's Treasure Map (item 175); picking it up still gives the map"))
                    }
                    _ => {}
                }
                let given = events.iter().flat_map(|(_, e)| &e.actions).any(|a| matches!(a, Action::Map { world, dig } if *dig == id && world.is_none_or(|w| w == pack)));
                if d.map.is_none() && !given {
                    warn(&mut out, id, format!("dig {id} has no map in this world: nothing gives it here (map ITEM on its line, or an event's map {id}); fine if another world's event gives it"));
                }
            }
            Piece::Breakable(b) => {
                if let Some(a) = b.after {
                    if a == id {
                        err(&mut out, id, format!("breakable {id} comes after itself (after names the breakable whose break shows this one)"));
                    } else if !is(a, &["breakable"]) {
                        err(&mut out, id, format!("breakable {id} comes after {a}, but {} (after names an added breakable)", what(a)));
                    } else {
                        // Each `after` names the stage before; a chain that comes back round is never shown.
                        let mut seen_here = std::collections::BTreeSet::from([id]);
                        let mut at = Some(a);
                        while let Some(k) = at {
                            if !seen_here.insert(k) {
                                if k == id {
                                    err(&mut out, id, format!("breakable {id}'s chain comes back round to it (each after names the one before): none of them is ever shown"));
                                }
                                break;
                            }
                            at = match edits.pieces.get(&k) {
                                Some(Piece::Breakable(x)) => x.after,
                                _ => None,
                            };
                        }
                    }
                }
            }
            Piece::Water(w) => {
                if let Some(b) = w.back.filter(|&b| b != 0 && !is(b, &["point"])) {
                    err(&mut out, id, format!("water {id} sends the hero back to point {b}, but {}", what(b)));
                }
            }
            Piece::Cut(k) if k.back.is_some_and(|b| b != 0 && !is(b, &["point"])) => {
                let b = k.back.unwrap_or(0);
                err(&mut out, id, format!("cut {id} sends the hero back to point {b}, but {}", what(b)));
            }
            Piece::Boss(b) if b.back.is_some_and(|n| n != 0 && !is(n, &["point"])) => {
                let n = b.back.unwrap_or(0);
                err(&mut out, id, format!("boss {id} sends the hero back to point {n}, but {}", what(n)));
            }
            // Part 87: a mode no action turns on, and one that takes nothing over.
            Piece::Mode(_) if !events.iter().any(|(_, e)| e.actions.contains(&Action::Mode { id, on: true })) => {
                warn(&mut out, id, format!("mode {id} is never on: no event has mode {id} on"))
            }
            Piece::Mode(m) if m.camera.is_none() && m.controls.is_none() && !m.hide && !m.hold && m.lives.is_none() && m.score.is_none() => {
                warn(&mut out, id, format!("mode {id} takes nothing over (give it a camera, controls, hide or hold)"))
            }
            // Part 88: lives that run out with nothing to say so, or that start at 0.
            Piece::Mode(Mode { lives: Some(n), .. }) if !outs.contains(n.as_str()) => {
                warn(&mut out, id, format!("mode {id}'s lives ({n}) run out with nothing to say so (add an event out {n}); then his next death is the game's own"))
            }
            Piece::Mode(Mode { lives: Some(n), .. }) if !set.contains(n.as_str()) => {
                warn(&mut out, id, format!("mode {id}'s lives ({n}) are never set, so he has none (set {n} 3 before mode {id} on)"))
            }
            // Part 91: prizes with no score to give them by, a score nothing sets, and a score or prizes with no end.
            Piece::Mode(m) if !m.prizes.is_empty() && m.score.is_none() => {
                warn(&mut out, id, format!("mode {id} has prizes but no score to give them by (add score NAME)"))
            }
            Piece::Mode(Mode { score: Some(n), .. }) if !set.contains(n.as_str()) => {
                warn(&mut out, id, format!("mode {id}'s score ({n}) is never set or added to, so it is 0"))
            }
            Piece::Mode(m) if (m.score.is_some() || !m.prizes.is_empty()) && !events.iter().any(|(_, e)| e.actions.iter().any(|a| matches!(a, Action::Finish { id: f, .. } if *f == id))) => {
                warn(&mut out, id, format!("mode {id} has a score or prizes, but nothing ends it won or lost (an event's mode {id} win or mode {id} lose)"))
            }
            // Part 88: a list's pieces are pieces of the level, and not lists.
            Piece::List(l) => {
                for &m in &l.members {
                    match kind(m) {
                        None => err(&mut out, id, format!("list {id} names {m}, but there is no piece {m}")),
                        Some("list") => err(&mut out, id, format!("list {id} names list {m} (a list's pieces aren't lists)")),
                        _ => {}
                    }
                }
                if !events.iter().any(|(_, e)| list_named(e, id)) {
                    warn(&mut out, id, format!("list {id} is never named by an action or test (pick {id}, or an action naming {id})"));
                }
            }
            Piece::Boss(b) if b.near == 0.0 && !events.iter().any(|(_, e)| e.actions.contains(&Action::Fight(id))) => {
                warn(&mut out, id, format!("boss {id} starts only by a fight action (near 0), and no event has fight {id}"))
            }
            // The Cloud Beast is fought here (part 55): one to a world (its companion is found by its world), and with
            // the hero's own things.
            Piece::Boss(b) if boss_fought_here(b.fight) && edits.pieces.iter().any(|(&o, p)| o < id && matches!(p, Piece::Boss(x) if boss_fought_here(x.fight))) => {
                err(&mut out, id, format!("boss {id} is a second Cloud Beast in this world (one stands in a world at a time)"))
            }
            Piece::Boss(b) if boss_fought_here(b.fight) && b.kit => {
                warn(&mut out, id, format!("boss {id}'s kit does nothing: the Cloud Beast is fought here, with the hero's own things"))
            }
            Piece::Hazard(h) => {
                if let Some(m) = h.model.filter(|&m| !is(m, &["model"])) {
                    err(&mut out, id, format!("hazard {id} carries {m}, but {} (model names an added model)", what(m)));
                }
                for p in h.points().into_iter().filter(|&p| !is(p, &["point"])) {
                    err(&mut out, id, format!("hazard {id} sends the hero to point {p}, but {} (add a point line: point {p} at X Y Z turn YAW 0 0)", what(p)));
                }
                if h.hurt == 0 && h.status.is_none() && h.end.is_none() {
                    warn(&mut out, id, format!("hazard {id} does nothing to the hero (give it hurt N, status NAME, kill, deadly or drop)"));
                } else if h.hurt == 0 && h.knock > 0.0 {
                    warn(&mut out, id, format!("hazard {id}'s knock pushes nothing: the game's knockback comes only with a hit (hurt 1 or more)"));
                }
                if h.off && !events.iter().flat_map(|(_, e)| &e.actions).any(|a| *a == Action::Hazard { id, on: true }) {
                    warn(&mut out, id, format!("hazard {id} starts off and no event switches it on (an action hazard {id} does)"));
                }
                if h.place.size.iter().any(|v| *v <= 0.01) {
                    err(&mut out, id, format!("hazard {id}'s area has no size (give it \"size W H D\")"));
                }
            }
            Piece::Plants(x) => {
                if x.spots.is_empty() && x.fill == 0 {
                    warn(&mut out, id, format!("plants {id} has no plants (paint some with the brush, or give it fill N)"));
                }
                if x.spots.len() > SPOTS_MOST {
                    warn(&mut out, id, format!("plants {id} has {} spots; more than {SPOTS_MOST} slow the game down", x.spots.len()));
                }
                if (user_world && x.world == pack) || (90_000..100_000).contains(&x.world) {
                    err(&mut out, id, format!("plants {id} take their models from world {}, which isn't a world of the disc (--level-catalog foliage lists them)", x.world));
                }
            }
            Piece::Shop(x) => {
                if let Some(k) = x.keeper.filter(|&k| !is(k, &["character"])) {
                    err(&mut out, id, format!("shop {id}'s keeper is {k}, but {} (keeper names an added character)", what(k)));
                }
                if !edits.pieces.values().any(|p| matches!(p, Piece::Added(a) if a.sale.is_some() && x.contains(a.place.at))) {
                    warn(&mut out, id, format!("shop {id} has no item for sale in its area (add an item with price P inside it)"));
                }
            }
            Piece::Hill(_) if !user_world => warn(&mut out, id, format!("hill {id} is in a world of the disc; only the user's worlds' ground has hills (it is kept but not made)")),
            Piece::Hill(_) | Piece::Paint(_) if based => {
                warn(&mut out, id, format!("{} {id} is in a world built on a disc world's land; only the user's own floor has hills and paint (it is kept but not made)", piece_word(p)))
            }
            Piece::Cut(_) if user_world && !based => warn(&mut out, id, format!("cut {id} is in your own world, which has no floors or walls of the disc to cut (it is kept but cuts nothing)")),
            Piece::Game(g) => {
                let word = g.kind.word();
                for (t, want, on) in g.kind.names() {
                    if !is(t, want) {
                        err(&mut out, id, format!("{word} {id}'s {on} names {t}, but {} ({on} names {})", what(t), match on {
                            "model" => "an added model",
                            "finish" | "spots" => "a point",
                            "from" | "to" => "an added character",
                            _ if word == "find" => "added items or characters",
                            _ => "added models, characters, items or scenery",
                        }));
                    }
                }
                match &g.kind {
                    GameKind::Find { things, spots, .. } if !spots.is_empty() && spots.len() < things.len() => {
                        warn(&mut out, id, format!("find {id} hides {} things at {} spots; each needs its own spot (the rest stay where they are)", things.len(), spots.len()))
                    }
                    GameKind::Delivery { from: Some(f), to, .. } if f == to => warn(&mut out, id, format!("delivery {id} goes from character {f} to itself")),
                    GameKind::Trial { finish: None, .. } if g.place.size.iter().any(|v| *v <= 0.01) => err(&mut out, id, format!("trial {id}'s gate has no size (give it \"size W H D\")")),
                    // Part 54: the world's one Mortog zone, and the Mortogs to hold in it.
                    GameKind::Shrine { need, .. } => {
                        if let Some(o) = edits.pieces.iter().find(|(o, q)| **o != id && matches!(q, Piece::Game(x) if matches!(x.kind, GameKind::Shrine { .. }))).map(|(o, _)| *o).filter(|&o| o < id) {
                            warn(&mut out, id, format!("shrine {id} and shrine {o} are in one world, which has one Mortog zone as the game's: the last one started takes it"));
                        }
                        if (g.place.size[0] - g.place.size[2]).abs() > 0.01 {
                            warn(&mut out, id, format!("shrine {id}'s zone is a disc as wide as its area ({}), not its depth ({})", g.place.size[0], g.place.size[2]));
                        }
                        let mortogs = edits.pieces.values().filter(|q| matches!(q, Piece::Added(a) if matches!(a.thing, Thing::Character { region: MORTOG_REGION, .. }))).count();
                        if mortogs > 0 && (mortogs as u32) < *need {
                            warn(&mut out, id, format!("shrine {id} needs {need} Mortogs to hold, but the world has {mortogs} of package {MORTOG_REGION}, so it can't be won with them alone"));
                        }
                    }
                    _ => {}
                }
                let starts = events.iter().flat_map(|(_, e)| &e.actions).any(|a| *a == Action::Game { id, on: true });
                let talked = matches!(g.kind, GameKind::Delivery { from: Some(_), .. });
                if (g.off || (matches!(g.kind, GameKind::Delivery { .. }) && !talked)) && !starts {
                    warn(&mut out, id, format!("{word} {id} starts only by an action, and no event starts it (an action game {id} start does)"));
                }
            }
            // A climbing piece (part 46): its look, and what keeps the game's grabs from taking hold of it.
            Piece::Climb(x) => {
                let word = x.kind.word();
                if let Some(m) = x.model.filter(|&m| !is(m, &["model", "scenery"])) {
                    err(&mut out, id, format!("{word} {id}'s look is {m}, but {} (model names an added model or scenery)", what(m)));
                }
                let [_, up, front] = x.place.axes();
                let [w, h, d] = x.place.size;
                match x.kind {
                    ClimbKind::Ladder | ClimbKind::Wall | ClimbKind::Ledge if front[1].abs() > 0.2 => {
                        warn(&mut out, id, format!("{word} {id}'s face leans too far for the hero to take hold of it (keep its pitch and roll near 0)"))
                    }
                    ClimbKind::Ceiling if up[1] < 0.99 => warn(&mut out, id, format!("climbwall {id}'s ceiling is tilted; the hero hangs only from a level ceiling (keep its pitch and roll at 0)")),
                    ClimbKind::Ladder if h < 4.75 => warn(&mut out, id, format!("ladder {id} is {h} high; the hero takes hold of a ladder only 4.75 or more under its top (make it at least 4.75 high)")),
                    ClimbKind::Ladder if (w - LADDER_SIZE[0]).abs() > 0.5 => {
                        warn(&mut out, id, format!("ladder {id} is {w} wide; the hero climbs every ladder 0.8 in from its side at its own -x (1.6 wide puts him in the middle)"))
                    }
                    ClimbKind::Wall | ClimbKind::Ceiling if w < 2.5 => warn(&mut out, id, format!("climbwall {id} is {w} wide; the hero takes hold only 1 in from its sides (make it 2.5 or wider)")),
                    ClimbKind::Ceiling if d < 2.5 => warn(&mut out, id, format!("climbwall {id}'s ceiling is {d} deep; the hero takes hold only 1 in from its ends (make it 2.5 or deeper)")),
                    ClimbKind::Line if front[0].hypot(front[2]) < 0.1 => warn(&mut out, id, format!("grabline {id} runs straight up and down; the hero takes hold only of lines that run across")),
                    ClimbKind::Line if d < 2.0 => warn(&mut out, id, format!("grabline {id} is {d} long; the hero reaches only its first half (make it 2 or longer)")),
                    _ => {}
                }
                // The first anchor of a level that gives no Rope Gun: the hero has it only from the story.
                let gun = crate::rope::ITEM as u32;
                let first_anchor = edits.pieces.iter().find(|(_, q)| matches!(q, Piece::Climb(c) if c.kind == ClimbKind::Anchor)).map(|(&k, _)| k) == Some(id);
                let given = edits.pieces.values().any(|q| match q {
                    Piece::Added(a) => matches!(a.thing, Thing::Item { id } if id == gun) || a.fight.drops.iter().any(|(i, _)| *i == gun),
                    Piece::Spawner(s) => s.fight.drops.iter().any(|(i, _)| *i == gun),
                    Piece::Chest(c) => matches!(c.reward, Reward::Item { id, .. } if id == gun),
                    _ => false,
                }) || events.iter().flat_map(|(_, e)| &e.actions).any(|a| matches!(a, Action::Give { item, .. } if *item == gun));
                if first_anchor && !given {
                    warn(&mut out, id, format!("anchor {id} is fired at with the Rope Gun (item {gun}), which nothing in this level gives: the hero has it only if the story gave it (an item, a chest or an event's give {gun} gives it here)"));
                }
            }
            Piece::Puzzle(x) => {
                for (error, m) in puzzle_problems(&edits, &events, id, x) {
                    if error {
                        err(&mut out, id, m);
                    } else {
                        warn(&mut out, id, m);
                    }
                }
            }
            Piece::Mover(m) => {
                for &t in &m.things {
                    if !is(t, &["model", "scenery", "box", "ramp", "cylinder", "steps", "wall", "effect"]) {
                        err(&mut out, id, format!("mover {id} carries {t}, but {} (things names added models and scenery, solids and effects)", what(t)));
                    } else if carried.get(&t).is_some_and(|&first| first != id) {
                        warn(&mut out, id, format!("mover {id} carries {t}, which mover {} carries too (the one with the higher id wins)", carried[&t]));
                    }
                }
                let starts = events.iter().flat_map(|(_, e)| &e.actions).any(|a| matches!(a, Action::Mover { id: t, go: MoverDo::Start | MoverDo::Back, .. } if *t == id));
                if m.off && !starts {
                    warn(&mut out, id, format!("mover {id} starts stopped and no event starts it, so it never moves (an action mover {id} start starts it)"));
                }
            }
            Piece::Sign(s) if s.on.is_some_and(|m| !is(m, &["model", "scenery"])) => {
                let m = s.on.unwrap_or(0);
                err(&mut out, id, format!("sign {id} puts its words on {m}, but {} (on names an added model or scenery: a sign of the disc)", what(m)))
            }
            Piece::Effect(e) if e.off && !copied.contains(&id) && !events.iter().flat_map(|(_, e)| &e.actions).any(|a| *a == Action::Effect { id, on: true }) => {
                warn(&mut out, id, format!("effect {id} starts off and no event starts it, so it never plays (an action effect {id} start starts it)"))
            }
            Piece::Lamp(l) if l.off && !events.iter().flat_map(|(_, e)| &e.actions).any(|a| *a == Action::Show(id)) => {
                warn(&mut out, id, format!("lamp {id} starts off and no event shows it, so it stays off (an action show {id} turns it on)"))
            }
            Piece::Solid(s) if s.shape == Shape::Steps && slope_degrees(s.place.size[1], s.place.size[2]) > RAMP_LIMIT_DEGREES => warn(
                &mut out,
                id,
                format!("steps {id} rise at {:.0} degrees, steeper than the hero walks up ({RAMP_LIMIT_DEGREES}): make them deeper or lower", slope_degrees(s.place.size[1], s.place.size[2])),
            ),
            Piece::Hill(h) if h.is_rock() => {
                let (_, high, _) = h.opening();
                if matches!(h.shape - ROCK_SHAPES, 1 | 2) && high < ROCK_OPENING_LOW {
                    warn(&mut out, id, format!("hill {id}'s opening is {high:.1} high; the hero needs {ROCK_OPENING_LOW} to walk in (make it higher)"));
                }
                if h.shape == ROCK_SHAPES + 3 && slope_degrees(h.place.size[1], h.place.size[2]) > RAMP_LIMIT_DEGREES {
                    let deg = slope_degrees(h.place.size[1], h.place.size[2]);
                    warn(&mut out, id, format!("hill {id}'s steps rise at {deg:.0} degrees, steeper than the hero walks up ({RAMP_LIMIT_DEGREES}): make them deeper or lower"));
                }
            }
            _ => {}
        }
        let at = p.place().at;
        if user_world && !based && (at[0].abs() > USER_FLOOR_HALF || at[2].abs() > USER_FLOOR_HALF) {
            warn(&mut out, id, format!("{} {id} at x {} z {} is off the floor (it reaches {USER_FLOOR_HALF} each way from 0 0)", piece_word(p), at[0], at[2]));
        }
    }
    if user_world && edits.start.is_none() {
        out.push(Problem { line: 1, error: false, message: "no start line: the hero arrives at 0 0 0 facing +z (add: start at X Y Z turn YAW 0 0)".into() });
    }
    out.sort_by_key(|p| (p.line, !p.error));
    (edits, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "neo-rs level 1
# a comment
name \"Reed \\\"field\\\" west\"
ground sand
sky 3
start at 0 0 0 turn 180 0 0
object 12 at 10.5 0 -3.25 turn 90 0 0
object 13 hide
scenery 0 6320 3 at -1850 41 1120 turn 45 0 0
scenery 1 0 0 hide
add 1 model 909 4 at 1 2 3 size 2 2 2
add 2 character 910 3 at 4 0 4 hide
add 5 item 98 at 1 0 1
solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6
solid 6 box at 0 0 -5 size 8 4 0.5 invisible
savepoint 7 at 3 0 3
door 8 go 91001 2 exit at 0 0 12 turn 90 0 0 size 3 4 1
chest 9 951 0 item 55 2 at -4 0 6 turn 45 0 0
chest 10 947 3 money 50 at 4 0 6
door 11 warp 951 0 at 0 0 -12 size 3 4 1
breakable 12 909 3 money 20 once at 6 0 -6 turn 30 0 0
hill 13 flat at 20 0 20 turn 45 0 0 size 30 6 20
water 14 deep back 0 at -20 -1 0 size 12 1 8
water 15 wade at -40 0 0 size 6 1 6
camera 16 at 0 5 -10 turn 0 20 0
camera 17 fov 35 at 10 3 0 turn -90 0 0
event 18 enter do camera 16; line 909 4; glide 17 2.5; camera 16 look; camera off; movie 4
event 4 box at 5 1 5 size 2 2 2 once if flag 300 off do show 2; flag 300 on; text \"Look out!\\nRun.\"
";

    #[test]
    fn boss_fights_read_write_and_check() {
        let text = "neo-rs level 1
point 1 at 0 0 -20
boss 2 knight back 1 kit at 0 0 20 turn 180 0 0
boss 3 king near 0 at 30 0 20
boss 4 gelert near 12.5 at -30 0 20 hide
event 5 defeat 2 once ever do text \"Beaten!\"; hide 4
event 6 enter do fight 4
boss 7 serpent back 9 at 0 0 40
event 8 enter do fight 1
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Boss(b)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!(*b, Boss { fight: 3, place: Place { at: [0.0, 0.0, 20.0], turn: [180.0, 0.0, 0.0], size: [1.0; 3] }, near: BOSS_NEAR, back: Some(1), kit: true, hidden: false });
        let Some(Piece::Boss(b)) = edits.pieces.get(&4) else { panic!() };
        assert_eq!((BOSS_FIGHTS[b.fight as usize], b.near, b.hidden, b.kit), ("gelert", 12.5, true, false));
        let Some(Piece::Event(e)) = edits.pieces.get(&6) else { panic!() };
        assert_eq!(e.actions, vec![Action::Fight(4)]);
        // Written back the same, and read again the same.
        let again = Edits::parse(&edits.write()).0;
        assert_eq!(again.pieces, edits.pieces);
        assert!(edits.write().contains("boss 2 knight back 1 kit at 0 0 20 turn 180 0 0\n"), "{}", edits.write());
        assert!(edits.write().contains("boss 3 king near 0 at 30 0 20\n"));
        // A boss with no fight starts only by an action, a defeat may name a boss, and fight names only a boss.
        let (_, problems) = check(text, 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("boss 3 starts only by a fight action"), "{problems:?}");
        assert!(!said("boss 4 starts only"), "{problems:?}");
        assert!(!problems.iter().any(|q| q.message.starts_with("event 5")), "{problems:?}");
        assert!(said("boss 7 sends the hero back to point 9, but there is no piece 9"), "{problems:?}");
        assert!(said("event 8 starts boss fight 1, but piece 1 is a point"), "{problems:?}");
        // Talk still names only a character.
        let (_, problems) = check("neo-rs level 1\nboss 1 knight\nevent 2 talk 1 do heal\n", 91000, true);
        assert!(problems.iter().any(|q| q.error && q.message.contains("event 2 waits for character 1")), "{problems:?}");
        // Wrong words.
        for bad in ["boss 1 dragon", "boss 1 knight near 60", "boss 1 knight near -1", "boss 1 knight kit kit size 2 2 2 extra", "boss 1"] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
        assert_eq!(piece_word(&Piece::Boss(Boss { fight: 0, place: Place::default(), near: 0.0, back: None, kit: false, hidden: false })), "boss");
        // Part 55: the new fights, lost and won naming a boss, one Cloud Beast to a world, and its kit doing nothing.
        let text = "neo-rs level 1
boss 1 cloud kit at 0 0 0
boss 2 darkest near 0 at 0 0 30
boss 3 fyora kit at 20 0 30
boss 4 arena5 back 0 at -20 0 30
boss 5 cloud at 40 0 0
event 6 lost 2 do fight 2
event 7 won 4 do text \"Champion!\"
event 8 lost 9 do heal
point 9 at 0 0 -5
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let fight = |id: u32| match edits.pieces.get(&id) {
            Some(Piece::Boss(b)) => BOSS_FIGHTS[b.fight as usize],
            _ => "",
        };
        assert_eq!([fight(1), fight(2), fight(3), fight(4), fight(5)], ["cloud", "darkest", "fyora", "arena5", "cloud"]);
        assert!(boss_fought_here(BOSS_FIGHTS.iter().position(|w| *w == "cloud").unwrap() as u32));
        assert!(!(0..BOSS_FIGHTS.len() as u32).any(|k| boss_fought_here(k) && BOSS_FIGHTS[k as usize] != "cloud"));
        assert_eq!(Edits::parse(&edits.write()).0.pieces, edits.pieces);
        let (_, problems) = check(text, 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("boss 5 is a second Cloud Beast in this world"), "{problems:?}");
        assert!(!said("boss 1 is a second"), "{problems:?}");
        assert!(said("boss 1's kit does nothing"), "{problems:?}");
        assert!(!said("boss 3's kit"), "{problems:?}");
        assert!(!problems.iter().any(|q| q.message.starts_with("event 6") || q.message.starts_with("event 7")), "{problems:?}");
        assert!(said("event 8 waits for game 9 to end, but piece 9 is a point"), "{problems:?}");
        // The ring: the first point at the boss, the middle 20 ahead of it, every point 20 from the middle, facing it.
        let ring = cloud_ring(&Place { at: [5.0, 2.0, 0.0], turn: [90.0, 0.0, 0.0], size: [1.0; 3] });
        let ahead = Place { at: [5.0, 2.0, 0.0], turn: [90.0, 0.0, 0.0], size: [1.0; 3] }.axes()[2];
        let middle = [5.0 + ahead[0] * CLOUD_RING, 2.0, ahead[2] * CLOUD_RING];
        assert!((ring[0].0[0] - 5.0).abs() < 1e-4 && ring[0].0[2].abs() < 1e-4, "{ring:?}");
        for (p, f) in ring {
            let d = [middle[0] - p[0], middle[2] - p[2]];
            assert!((d[0].hypot(d[1]) - CLOUD_RING).abs() < 1e-3 && p[1] == 2.0, "{ring:?}");
            assert!((f[0] * d[0] + f[2] * d[1]) / CLOUD_RING > 0.999, "{ring:?}");
        }
        // Neighbours 60 degrees apart: as far apart as the ring is wide.
        let gap = (ring[1].0[0] - ring[0].0[0]).hypot(ring[1].0[2] - ring[0].0[2]);
        assert!((gap - CLOUD_RING).abs() < 1e-3, "{gap}");
    }

    #[test]
    fn shops_prices_and_what_was_sold_read_write_and_check() {
        let text = "neo-rs level 1
add 1 item 50 at 0 0 1 price 30 stock 2
add 2 item 98 at 1 0 1 price never hide
add 3 character 1101 2 at 0 0 3
shop 4 times 2.5 keeper 3 at 0 0 0
shop 5 off at 0 0 40 size 2 2 2
event 6 bought 1 do shop 4 off
event 7 bought do shop 5
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Added(a)) = edits.pieces.get(&1) else { panic!() };
        assert_eq!(a.sale, Some(Sale { price: 30, stock: Some(2) }));
        let Some(Piece::Added(b)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!(b.sale, Some(Sale { price: SALE_NEVER, stock: None }));
        let Some(Piece::Shop(x)) = edits.pieces.get(&4) else { panic!() };
        assert_eq!((x.times, x.keeper, x.off, x.place.size), (2.5, Some(3), false, SHOP_SIZE));
        assert!(x.contains([0.0, 0.0, 1.0]) && !x.contains([0.0, 0.0, 5.0]));
        assert_eq!((x.price(30), x.price(SALE_NEVER), x.price(20000)), (75, SALE_NEVER, 32767));
        let Some(Piece::Event(e)) = edits.pieces.get(&6) else { panic!() };
        assert_eq!((e.trigger.clone(), e.actions.clone()), (Trigger::Bought(Some(1)), vec![Action::Shop { id: 4, on: false }]));
        let w = edits.write();
        for line in ["add 1 item 50 at 0 0 1 price 30 stock 2\n", "add 2 item 98 at 1 0 1 price never hide\n", "shop 4 times 2.5 keeper 3 size 8 4 8\n", "shop 5 off at 0 0 40 size 2 2 2\n", "event 6 bought 1 do shop 4 off\n", "event 7 bought do shop 5\n"] {
            assert!(w.contains(line), "{line} in {w}");
        }
        assert_eq!(Edits::parse(&w).0, edits);
        // The Inspector's settings.
        assert_eq!(look_settings(&edits.pieces[&1]).as_deref(), Some("price 30 stock 2"));
        assert_eq!(look_settings(&edits.pieces[&4]).as_deref(), Some("times 2.5 keeper 3"));
        let q = with_look_settings(&edits.pieces[&1], "price 5").unwrap();
        assert!(matches!(&q, Piece::Added(z) if z.sale == Some(Sale { price: 5, stock: None }) && z.place == a.place));
        assert!(with_look_settings(&edits.pieces[&1], "stock 3").is_err());
        // The events: anything bought, an item, or anything from a shop.
        let bought = |item, shop| Happening::Bought { item, shop };
        let any = Trigger::Bought(None);
        let fits = |t: &Trigger, h: Happening| matches!((t, &h), (Trigger::Bought(w), Happening::Bought { item, shop }) if w.is_none_or(|w| w == *item || Some(w) == *shop));
        assert!(fits(&any, bought(9, None)) && fits(&Trigger::Bought(Some(4)), bought(1, Some(4))) && !fits(&Trigger::Bought(Some(4)), bought(1, Some(5))));
        // What was sold is kept with the saved game.
        let mut p = Progress::default();
        p.sold.insert((91000, 1), 2);
        assert!(!p.is_empty());
        let mut s = String::new();
        p.write_into(&mut s);
        assert_eq!(s, "sold 91000 1 2\n");
        // The checker.
        let (_, problems) = check("neo-rs level 1
add 1 item 50 at 0 0 1
add 2 model 909 1 at 0 0 0
shop 3 keeper 2 at 0 0 30
event 4 bought 1 do heal
event 5 bought 2 do shop 2
", 91000, true);
        let said = |w: &str| problems.iter().any(|p| p.message.contains(w));
        assert!(said("it has no price"), "{problems:?}");
        assert!(said("bought names an added item for sale or a shop"), "{problems:?}");
        assert!(said("shop names a shop line"), "{problems:?}");
        assert!(said("keeper names an added character"), "{problems:?}");
        assert!(said("shop 3 has no item for sale"), "{problems:?}");
        for bad in ["add 1 item 50 price -1", "add 1 item 50 price 10001", "add 1 item 50 price 5 stock 0", "add 1 item 50 stock 3", "add 1 character 1 1 price 5", "shop 1 times 0", "shop 1 keeper", "event 1 enter do shop"] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
    }

    #[test]
    fn spawners_fights_and_the_kill_memory_read_write_and_check() {
        let text = "neo-rs level 1
add 1 character 1101 2 at 5 0 5 drop 98 drop 99 25 money 30 alarm 2 stays
spawner 2 character 1101 2 count 4 alive 2 every 1.5 waves 3 rest 5 drop 98 50 money 10 at 0 0 20 size 12 4 8
spawner 3 character 1101 2 off at 0 0 40
event 4 cleared 2 if alive 2 = 0 and hp 1 > 10 do spawn 3; spawn 2 off
event 5 cleared 2 3 do give 98 1
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Added(a)) = edits.pieces.get(&1) else { panic!() };
        assert_eq!(a.fight, Fight { drops: vec![(98, 100), (99, 25)], money: 30, alarm: Some(2), stays: true });
        let Some(Piece::Spawner(x)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!((x.region, x.ordinal, x.count, x.alive, x.every, x.waves, x.rest, x.off), (1101, 2, 4, Some(2), 1.5, 3, 5.0, false));
        assert_eq!(x.fight, Fight { drops: vec![(98, 50)], money: 10, alarm: None, stays: false });
        assert_eq!(x.place.size, [12.0, 4.0, 8.0]);
        assert_eq!(x.most(), 2);
        assert!(x.contains([5.9, 1.0, 23.9]) && !x.contains([6.1, 1.0, 20.0]) && !x.contains([0.0, 5.0, 20.0]));
        let Some(Piece::Spawner(y)) = edits.pieces.get(&3) else { panic!() };
        assert!(y.off && y.place.size == SPAWN_SIZE && y.count == SPAWN_COUNT && y.most() == SPAWN_COUNT);
        let Some(Piece::Event(e)) = edits.pieces.get(&4) else { panic!() };
        assert_eq!(e.trigger, Trigger::Cleared { id: 2, wave: None });
        assert_eq!(e.tests, vec![Test::Alive { id: 2, op: Op::Eq, n: 0 }, Test::Hp { id: 1, op: Op::Gt, n: 10 }]);
        assert_eq!(e.actions, vec![Action::Spawn { id: 3, on: true }, Action::Spawn { id: 2, on: false }]);
        assert!(matches!(&edits.pieces[&5], Piece::Event(e) if e.trigger == Trigger::Cleared { id: 2, wave: Some(3) }));
        // Written back as read.
        let w = edits.write();
        assert!(w.contains("spawner 2 character 1101 2 count 4 alive 2 every 1.5 waves 3 rest 5 drop 98 50 money 10 at 0 0 20 size 12 4 8\n"), "{w}");
        assert!(w.contains("spawner 3 character 1101 2 off at 0 0 40 size 10 4 10\n"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        // The settings typed in the Inspector.
        let p = &edits.pieces[&2];
        assert_eq!(look_settings(p).as_deref(), Some("character 1101 2 count 4 alive 2 every 1.5 waves 3 rest 5 drop 98 50 money 10"));
        let q = with_look_settings(p, "character 1101 3 waves 2 stays").unwrap();
        assert_eq!(look_settings(&edits.pieces[&1]).as_deref(), Some("drop 98 drop 99 25 money 30 alarm 2 stays"));
        assert!(matches!(with_look_settings(&edits.pieces[&1], "money 5").unwrap(), Piece::Added(b) if b.fight == Fight { money: 5, ..Fight::default() } && b.place == a.place));
        assert!(with_look_settings(&edits.pieces[&1], "money 5 at 1 2 3").is_err());
        assert!(matches!(&q, Piece::Spawner(z) if z.ordinal == 3 && z.waves == 2 && z.fight.stays && z.place == x.place));
        // A wave cleared runs its events.
        let mut run = EventRun::default();
        let e5 = match &edits.pieces[&5] {
            Piece::Event(e) => e.clone(),
            _ => panic!(),
        };
        let _ = run.step([(5, &e5)], [0.0; 3], &[], |_, _| true);
        assert!(run.step([(5, &e5)], [0.0; 3], &[Happening::Cleared(2, 2)], |_, _| true).is_empty());
        assert_eq!(run.step([(5, &e5)], [0.0; 3], &[Happening::Cleared(2, 3)], |_, _| true), vec![5]);
        // The checker.
        let bad = "neo-rs level 1
add 1 item 98
spawner 2 character 1101 2 waves 2
event 3 cleared 1 do spawn 1 off
event 4 cleared 2 5 if alive 1 > 0 and hp 2 > 0 do heal
event 5 cleared 2 do step \"Road\" next
event 6 cleared 2 2 do done \"Road\"
";
        let (_, problems) = check(bad, 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("event 3 waits for spawner 1's wave"), "{problems:?}");
        assert!(said("event 3 stops spawner 1"), "{problems:?}");
        assert!(said("wave 5 of spawner 2, which has only 2"), "{problems:?}");
        assert!(said("event 4 tests the health of 2"), "{problems:?}");
        assert!(said("event 4 counts the standing enemies of 1"), "{problems:?}");
        // A quest moved on by each wave's end, and not by the last one's.
        assert!(said("event 5 moves a quest on at the end of each of spawner 2's 2 waves"), "{problems:?}");
        assert!(!said("event 6 moves a quest on"), "{problems:?}");
        // Wrong words.
        for bad in ["add 1 item 98 drop 5", "add 1 character 1 1 drop 5 0", "add 1 character 1 1 alarm 255", "spawner 1 1101 2", "spawner 1 character 1101 2 count 0", "spawner 1 character 1101 2 alive 16", "spawner 1 character 1101 2 waves 21", "event 1 cleared 2 0 do heal", "event 1 enter if alive 2 do heal"] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
        // The kill memory is saved with the game.
        let mut p = Progress::default();
        p.dead.insert((91000, 1));
        assert!(!p.is_empty());
        let t = Progress::write_slots(&[(7, p.clone())]);
        assert!(t.contains("dead 91000 1\n"), "{t}");
        assert_eq!(Progress::parse_slots(&t).0, vec![(7, p)]);
    }

    #[test]
    fn talks_and_their_nodes_read_write_and_check() {
        let text = "neo-rs level 1
add 1 character 1026 3 at 0 0 0
talk 2 1 at 1 0 0 once ever if flag 5 off
node 2 1 \"Hector\" \"Halt! Who goes there?\" emote 12 then 2
node 2 2 hero \"A friend.\" hero 40 ask \"Pass\" 3 \"Fight\" 4
node 2 3 \"Hector\" \"On you go.\" do flag 5 on; give 98 1
node 2 4 none \"\" ask \"A\" 0 \"B\" 0 \"C\" 3
talk 5 town \"Wymond\"
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Talk(t)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!(t.who, TalkWho::Added(1));
        assert_eq!(t.once, Once::Ever);
        assert_eq!(t.tests, vec![Test::Flag { flag: 5, on: false }]);
        assert_eq!(t.nodes.len(), 4);
        assert_eq!(t.nodes[&1].emote, Some(12));
        assert_eq!(t.nodes[&2].speaker, Speaker::Hero);
        assert_eq!(t.nodes[&2].hero_emote, Some(40));
        assert_eq!(t.nodes[&2].next, NodeNext::Ask(vec![("Pass".into(), 3), ("Fight".into(), 4)]));
        assert_eq!(t.nodes[&3].actions, vec![Action::Flag { flag: 5, on: true }, Action::Give { item: 98, n: 1 }]);
        assert_eq!(t.nodes[&4].speaker, Speaker::None);
        assert!(matches!(&edits.pieces[&5], Piece::Talk(t) if t.who == TalkWho::Town("Wymond".into()) && t.nodes.is_empty()));
        // Written back as read.
        let w = edits.write();
        assert!(w.contains("talk 2 1 at 1 0 0 once ever if flag 5 off\nnode 2 1 \"Hector\" \"Halt! Who goes there?\" emote 12 then 2\n"), "{w}");
        assert!(w.contains("node 2 2 hero \"A friend.\" hero 40 ask \"Pass\" 3 \"Fight\" 4\n"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        for n in t.nodes.values() {
            assert_eq!(read_node_text(&node_text(n)).as_ref(), Ok(n));
        }
        assert!(read_node_text("hero \"a\" then").is_err());
        // The checker: a missing node, a node never reached, no nodes, an owner that isn't a character, and a node's
        // action checked as an event's (named as the talk's).
        let bad = "neo-rs level 1
add 1 character 1026 3
point 9
talk 2 1
node 2 1 \"A\" \"a\" then 7
node 2 3 \"A\" \"b\" do show 9
talk 4 9
node 4 1 \"A\" \"c\"
talk 5 1
";
        let (_, problems) = check(bad, 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("node 1 of talk 2 goes to node 7, which talk 2 doesn't have"), "{problems:?}");
        assert!(said("talk 2's nodes 3 are never reached"), "{problems:?}");
        assert!(said("talk 5 has no nodes"), "{problems:?}");
        assert!(said("talk 4 waits for character 9"), "{problems:?}");
        assert!(said("talk 2 shows or hides 9"), "{problems:?}");
        // Wrong words.
        for bad in ["node 2 1 \"A\" \"b\"", "talk 1\nnode 1 0 \"A\" \"b\"", "add 1 character 1 1\ntalk 2 1\nnode 2 1 \"A\" \"b\" ask \"x\" 1", "add 1 character 1 1\ntalk 2 1\nnode 2 1 Bob \"b\"", "add 1 character 1 1\ntalk 2 1\nnode 2 1 \"A\" \"b\" ask \"a\" 1 \"b\" 1 \"c\" 1 \"d\" 1 \"e\" 1", "add 1 character 1 1\ntalk 2 1\nnode 2 1 \"A\" \"b\"\nnode 2 1 \"A\" \"c\""] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
    }

    #[test]
    fn a_copy_of_a_disc_world_keeps_its_script_reads_writes_and_checks() {
        // Part 102: `base PACK script` and the parts of the land's script switched off.
        let text = "neo-rs level 1
name \"Copy of the village\"
base 1023 script
script trigger 17 off
script trigger 3 off
script character 1023 4 off
script character 1026 2 off
add 1 character 1023 5 at 0 0 0 own
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let level = edits.level.as_ref().unwrap();
        assert_eq!((level.base, level.keep_script), (Some(1023), true));
        assert_eq!(level.script_off.triggers.iter().copied().collect::<Vec<_>>(), vec![3, 17]);
        assert_eq!(level.script_off.characters.iter().copied().collect::<Vec<_>>(), vec![(1023, 4), (1026, 2)]);
        let w = edits.write();
        assert!(w.contains("base 1023 script
script trigger 3 off
script trigger 17 off
script character 1023 4 off
script character 1026 2 off
"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        let (_, problems) = check(text, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
        // A plain base keeps no script (and writes none); its parts can't be switched off.
        let (plain, errors) = Edits::parse("neo-rs level 1
base 1023
");
        assert!(errors.is_empty() && !plain.level.as_ref().unwrap().keep_script);
        assert!(plain.write().contains("base 1023
"));
        let (_, problems) = check("neo-rs level 1
base 1023
script trigger 17 off
", 91000, true);
        assert!(problems.iter().any(|p| p.error && p.line == 3 && p.message.contains("write base 1023 script")), "{problems:?}");
        let (_, problems) = check("neo-rs level 1
name \"Flat\"
script character 1023 4 off
", 91000, true);
        assert!(problems.iter().any(|p| p.error && p.message.contains("doesn't keep its land's script")), "{problems:?}");
        // Only a user's world keeps a land's script.
        let (_, problems) = check("neo-rs level 1
base 1023 script
", 1023, false);
        assert!(problems.iter().any(|p| p.error && p.message.contains("this is a world of the disc")), "{problems:?}");
        // Wrong words.
        for bad in ["base 1023 scripts", "script trigger 17", "script trigger x off", "script character 1023 off", "script object 4 off", "script trigger 17 on", "script trigger 17 off
script trigger 17 off", "script character 1023 4 off now"] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1
base 1023 script
{bad}
"));
            assert!(!errors.is_empty(), "{bad}");
        }
    }

    #[test]
    fn a_world_on_a_disc_worlds_land_reads_writes_and_checks() {
        let text = "neo-rs level 1
name \"On the village\"
base 1023
start at 5 0 5
add 1 character 1023 4 at 300 0 400 own
add 2 character 1023 5 at 0 0 0
hill 3 round at 1 0 1 size 10 2 10
cut 4 at 900 0 900 size 2 2 2
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(edits.level.as_ref().and_then(|l| l.base), Some(1023));
        assert!(matches!(&edits.pieces[&1], Piece::Added(a) if a.own));
        assert!(matches!(&edits.pieces[&2], Piece::Added(a) if !a.own));
        let w = edits.write();
        assert!(w.contains("base 1023\n"), "{w}");
        assert!(w.contains("add 1 character 1023 4 at 300 0 400 own\n"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        // On a land: no floor's edge, cuts cut its floors, hills aren't made.
        let (_, problems) = check(text, 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(!said("off the floor"), "{problems:?}");
        assert!(!said("cut 4"), "{problems:?}");
        assert!(said("hill 3 is in a world built on a disc world's land"), "{problems:?}");
        // Only a user's world is built on land; only a character acts as the game placed it.
        let (_, problems) = check(text, 1023, false);
        assert!(problems.iter().any(|q| q.error && q.message.contains("only one of the user's worlds")), "{problems:?}");
        let (_, errors) = Edits::parse("neo-rs level 1\nadd 1 item 98 at 0 0 0 own\n");
        assert!(!errors.is_empty());
        let (_, errors) = Edits::parse("neo-rs level 1\nbase\n");
        assert!(!errors.is_empty());
    }

    #[test]
    fn land_doors_read_write_and_check() {
        let text = "neo-rs level 1\nbase 1023\ndoor 5 land 3 exit at 1 0 2 turn 90 0 0 size 4 9 1\ndoor 7 land 0 touch at 0 0 0 size 3 4 1\nevent 6 enter do landdoor 2\n";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(&edits.pieces[&5], Piece::Door(d) if d.to == Action::LandDoor { door: 3 } && d.exit && !d.touch));
        assert!(matches!(&edits.pieces[&7], Piece::Door(d) if d.to == Action::LandDoor { door: 0 } && d.touch));
        assert!(matches!(&edits.pieces[&6], Piece::Event(e) if e.actions == vec![Action::LandDoor { door: 2 }]));
        let w = edits.write();
        assert!(w.contains("door 5 land 3 exit at 1 0 2 turn 90 0 0 size 4 9 1\n"), "{w}");
        assert!(w.contains("event 6 enter do landdoor 2\n"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        let (_, problems) = check(text, 91000, true);
        assert!(problems.iter().all(|p| !p.message.contains("land's door")), "{problems:?}");
        // Without a land: each one is an error.
        let flat = text.replace("base 1023\n", "");
        let (_, problems) = check(&flat, 91000, true);
        let errs: Vec<&Problem> = problems.iter().filter(|p| p.error && p.message.contains("takes the land's door")).collect();
        assert_eq!(errs.len(), 3, "{problems:?}");
        assert!(Edits::parse("neo-rs level 1\ndoor 5 land at 0 0 0\n").1.len() == 1);
    }

    #[test]
    fn own_stay_and_home_read_write_and_check() {
        let text = "neo-rs level 1\nbase 1023\nadd 1 character 1031 0 at 1 0 1 own stay\nadd 2 character 1031 0 at 2 0 2 own stay 5 hide\npoint 3 at 0 0 0\nevent 4 enter do home 1 wait; home 2\n";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(&edits.pieces[&1], Piece::Added(a) if a.own && a.stay == Some(0.0)));
        assert!(matches!(&edits.pieces[&2], Piece::Added(a) if a.own && a.stay == Some(5.0) && a.hidden));
        assert!(matches!(&edits.pieces[&4], Piece::Event(e) if e.actions == vec![Action::Home { who: 1, wait: true }, Action::Home { who: 2, wait: false }]));
        let w = edits.write();
        assert!(w.contains("add 1 character 1031 0 at 1 0 1 own stay\n"), "{w}");
        assert!(w.contains("add 2 character 1031 0 at 2 0 2 own stay 5 hide\n"), "{w}");
        assert!(w.contains("do home 1 wait; home 2\n"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        // A stay too far, one with a path, and `stay` without `own` (read as an unknown word) are errors.
        for bad in ["add 1 character 1031 0 at 0 0 0 own stay 500", "add 1 character 1031 0 at 0 0 0 walks 3 own stay", "add 1 character 1031 0 at 0 0 0 stay"] {
            assert_eq!(Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.len(), 1, "{bad}");
        }
        // `home` names an added character: a point is an error.
        let (_, problems) = check(&text.replace("home 2", "home 3"), 91000, true);
        assert!(problems.iter().any(|p| p.error && p.message.contains("sends 3 home")), "{problems:?}");
    }

    #[test]
    fn the_ai_guide_has_every_kind_of_line() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let has = |w: &str| guide.contains(&format!("`{w}"));
        for line in SAMPLE.lines().skip(1).filter(|l| !l.starts_with('#')) {
            let w = line.split_whitespace().next().unwrap_or("");
            assert!(has(w), "the guide has no `{w}`");
        }
        for w in ["boss", "kit", "cut", "emerge", "box", "cylinder", "talk", "talk town", "pickup", "defeat", "locked", "broken", "enter", "when", "timer", "flag", "value", "item", "money", "quest", "once", "after", "camera own", "camera off", "walks", "solid box", "solid off", "invisible", "loop", "key", "base", "own", "node", "ask", "then", "emote", "hero", "town", "spawner", "cleared", "alive", "hp", "drop", "alarm", "stays", "waves", "rest", "every", "shop", "price", "stock", "keeper", "times", "bought", "animname", "look ID", "hazard", "died", "died spare", "deadly", "cycle", "swing", "knock", "musiczone", "music back", "music off", "sting", "bank", "stop", "wheel", "trial", "find", "targets", "delivery", "copy", "finish", "things", "spots", "hits", "won", "lost", "clock", "score", "used", "mote", "element", "ladder", "climbwall", "ceiling", "ledge", "grabline", "anchor", "climb ladder", "mover", "slide", "turn", "swing", "pause", "smooth", "animate", "animate object", "block", "room", "plate", "hitswitch", "statue", "step", "gate", "seconds", "by", "reaction", "idle", "react", "switched", "switch", "facing", "flip", "lightzone", "sun", "ambient", "flow", "sky PACK", "dig", "dug", "map", "taken", "book", "sign", "reach", "press", "clock colour", "bar off", "message off", "mapicon", "touch", "exit", "credits", "campaign", "petpet", "shrine", "need", "darkest", "fyora", "arena1", "arena5", "cloud", "players"] {
            assert!(has(w), "the guide has no `{w}`");
        }
        // Every action's word (the schema test reads each kind of action back from its form's example).
        for f in ACTION_FORMS {
            assert!(has(f.word()), "the guide has no `{}`", f.word());
        }
    }

    /// Each kind of action, trigger and test, numbered: a new kind has to be numbered here (each match has them all,
    /// so it won't build until it is), then `the_schema_has_every_kind_the_parser_reads` asks for a form whose example
    /// makes it.
    const ACTION_KINDS: usize = 88;
    const TRIGGER_KINDS: usize = 28;
    const TEST_KINDS: usize = 26;
    fn action_kind(x: &Action) -> usize {
        match x {
            Action::Warp { .. } => 0,
            Action::Go { .. } => 1,
            Action::Text(_) => 2,
            Action::Say { .. } => 3,
            Action::Show(_) => 4,
            Action::Hide(_) => 5,
            Action::Flag { .. } => 6,
            Action::Set { .. } => 7,
            Action::Add { .. } => 8,
            Action::Give { .. } => 9,
            Action::Take { .. } => 10,
            Action::Money(_) => 11,
            Action::Heal => 12,
            Action::Quest { .. } => 13,
            Action::Done(_) => 14,
            Action::Step { .. } => 15,
            Action::Wait(_) => 16,
            Action::Save => 17,
            Action::Line { .. } => 18,
            Action::Camera { .. } => 19,
            Action::Glide { .. } => 20,
            Action::CameraOff => 21,
            Action::Movie(_) => 22,
            Action::Walk { .. } => 23,
            Action::Place { .. } => 24,
            Action::Face { .. } => 25,
            Action::Sound { .. } => 26,
            Action::Haze(_) => 27,
            Action::Move { .. } => 28,
            Action::Ride { .. } => 29,
            Action::Timer { .. } => 30,
            Action::Counter { .. } => 31,
            Action::Anim { .. } => 32,
            Action::Fight(_) => 33,
            Action::Break(_) => 34,
            Action::Spawn { .. } => 35,
            Action::Shop { .. } => 36,
            Action::Fade { .. } => 37,
            Action::Letterbox { .. } => 38,
            Action::Shake { .. } => 39,
            Action::Track { .. } => 40,
            Action::Hurt { .. } => 41,
            Action::HealBy(_) => 42,
            Action::Status { .. } => 43,
            Action::Kill => 44,
            Action::Control(_) => 45,
            Action::Checkpoint(_) => 46,
            Action::Drop(_) => 47,
            Action::Hazard { .. } => 48,
            Action::If(_) => 49,
            Action::Else => 50,
            Action::End => 51,
            Action::Repeat(_) => 52,
            Action::Meanwhile => 53,
            Action::Effect { .. } => 54,
            Action::Clock(_) => 55,
            Action::Game { .. } => 56,
            Action::Music(_) => 57,
            Action::Sting(_) => 58,
            Action::Loop { .. } => 59,
            Action::Switch { .. } => 60,
            Action::Swap(_) => 61,
            Action::Equip { .. } => 62,
            Action::Charge { .. } => 63,
            Action::Animate { .. } => 64,
            Action::Mover { .. } => 65,
            Action::Map { .. } => 66,
            Action::Bar { .. } => 67,
            Action::Message { .. } => 68,
            Action::Prompt { .. } => 69,
            Action::Exit { .. } => 70,
            Action::Credits => 71,
            Action::LandDoor { .. } => 72,
            Action::Home { .. } => 73,
            Action::Block { .. } => 74,
            Action::Gate { .. } => 75,
            Action::Flip { .. } => 76,
            Action::Turn { .. } => 77,
            Action::React { .. } => 78,
            Action::Mode { .. } => 79,
            Action::Random { .. } => 80,
            Action::Choose => 81,
            Action::Or => 82,
            // The runner's own mark, never in a level: no form, outside the counted kinds.
            Action::Player(_) => ACTION_KINDS,
            Action::Pick(_) => 83,
            Action::Best(_) => 84,
            Action::Finish { .. } => 85,
            Action::SpawnCopy(_) => 86,
            Action::Despawn(_) => 87,
        }
    }
    fn trigger_kind(x: &Trigger) -> usize {
        match x {
            Trigger::Area => 0,
            Trigger::Talk(_) => 1,
            Trigger::Town(_) => 2,
            Trigger::Locked(_) => 3,
            Trigger::Pickup(_) => 4,
            Trigger::Defeat(_) => 5,
            Trigger::Enter => 6,
            Trigger::When => 7,
            Trigger::Timer(_) => 8,
            Trigger::Broken(_) => 9,
            Trigger::Cleared { .. } => 10,
            Trigger::Bought(_) => 11,
            Trigger::Died { .. } => 12,
            Trigger::Leave => 13,
            Trigger::Enters(_) => 14,
            Trigger::Hit => 15,
            Trigger::Won(_) => 16,
            Trigger::Lost(_) => 17,
            Trigger::Used { .. } => 18,
            Trigger::Dug(_) => 19,
            Trigger::Press(_) => 20,
            Trigger::Switched { .. } => 21,
            Trigger::Petpet(_) => 22,
            Trigger::Button { .. } => 23,
            Trigger::Out(_) => 24,
            Trigger::Gone(_) => 25,
            Trigger::Touch { .. } => 26,
            Trigger::HitPiece { .. } => 27,
        }
    }
    fn test_kind(x: &Test) -> usize {
        match x {
            Test::Flag { .. } => 0,
            Test::Value { .. } => 1,
            Test::Item { .. } => 2,
            Test::Money { .. } => 3,
            Test::Quest { .. } => 4,
            Test::Step { .. } => 5,
            Test::Alive { .. } => 6,
            Test::Hp { .. } => 7,
            Test::HeroHp { .. } => 8,
            Test::Near { .. } => 9,
            Test::Hero(_) => 10,
            Test::Chance(_) => 11,
            Test::Time { .. } => 12,
            Test::Movie { .. } => 13,
            Test::Clock { .. } => 14,
            Test::Score { .. } => 15,
            Test::Mote { .. } => 16,
            Test::Dig { .. } => 17,
            Test::Switch { .. } => 18,
            Test::Gate { .. } => 19,
            Test::Facing { .. } => 20,
            Test::Petpet(_) => 21,
            Test::Players { .. } => 22,
            Test::Best { .. } => 23,
            Test::Spawned { .. } => 24,
            Test::Hits { .. } => 25,
        }
    }

    #[test]
    fn the_schema_has_every_kind_the_parser_reads() {
        use std::collections::BTreeSet;
        // What is wrong, all of it at once.
        let mut bad: Vec<String> = Vec::new();
        // Every form is named once in its table, its fields are described, each with a type of FIELD_TYPES.
        for table in [LINE_FORMS, TRIGGER_FORMS, TEST_FORMS, ACTION_FORMS, CAMPAIGN_FORMS] {
            let mut names = BTreeSet::new();
            for f in table {
                if !names.insert(f.name) || f.name.split(' ').next() != Some(f.word()) {
                    bad.push(format!("{}: named twice, or not after its word", f.name));
                }
                match form_parts(f) {
                    Ok((fields, _)) => bad.extend(fields.iter().filter(|u| !FIELD_TYPES.iter().any(|t| t.0 == u.field.ty)).map(|u| format!("{}: {} is of type {}", f.name, u.field.name, u.field.ty))),
                    Err(e) => bad.push(e),
                }
            }
        }
        let (fields, words) = form_parts(&LINE_FORMS.iter().find(|f| f.name == "hazard").copied().unwrap()).unwrap();
        assert!(fields.iter().any(|u| u.field.name == "HURT" && u.optional && u.field.max == Some(HAZARD_HURT_MOST as f64)));
        assert!(fields.iter().any(|u| u.field.name == "X" && !u.optional) && words.contains(&"deadly") && words.contains(&"plain"));
        let (fields, _) = form_parts(&ACTION_FORMS[0]).unwrap();
        assert_eq!((fields[0].field.ty, fields[0].quoted, fields[0].optional), ("text", true, false));
        // Lines: each example reads with no error, its last line is its own, and every piece kind is made.
        let mut pieces = BTreeSet::new();
        for f in LINE_FORMS {
            let (edits, errors) = Edits::parse(&format!("{HEADER}\n{}\n", f.example));
            if !errors.is_empty() || f.example.lines().last().and_then(|l| l.split(' ').next()) != Some(f.word()) {
                bad.push(format!("{}: {errors:?} (its example ends with its own line)", f.name));
            }
            pieces.extend(edits.pieces.values().map(|p| match p {
                Piece::Added(_) => "add",
                Piece::Solid(_) => "solid",
                p => piece_word(p),
            }));
            pieces.extend(edits.pieces.values().map(piece_word));
        }
        bad.extend(PIECE_WORDS.iter().chain(&["model", "character", "item", "scenery"]).filter(|w| !pieces.contains(*w)).map(|w| format!("no line form makes a {w}")));
        // Triggers, tests and actions: each example reads back as the kind it is for, and every kind has a form.
        let mut event = |line: String, f: &Form| match Edits::parse(&format!("{HEADER}\n{line}\n")) {
            (edits, errors) if errors.is_empty() && line.contains(&format!(" {}", f.word())) => match edits.pieces.get(&1) {
                Some(Piece::Event(e)) => Some(e.clone()),
                _ => None,
            },
            (_, errors) => {
                bad.push(format!("{}: {errors:?} (or its example doesn't have its word)", f.name));
                None
            }
        };
        let (mut triggers, mut tests, mut actions) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        for f in TRIGGER_FORMS {
            triggers.extend(event(f.example.to_string(), f).map(|e| trigger_kind(&e.trigger)));
        }
        for f in TEST_FORMS {
            tests.extend(event(format!("event 1 enter if {} do wait 1", f.example), f).and_then(|e| e.tests.first().map(test_kind)));
        }
        for f in ACTION_FORMS {
            actions.extend(event(format!("event 1 enter do {}", f.example), f).and_then(|e| e.actions.first().map(action_kind)));
        }
        drop(event);
        assert!(bad.is_empty(), "{bad:#?}");
        assert_eq!((triggers.len(), triggers.last()), (TRIGGER_KINDS, Some(&(TRIGGER_KINDS - 1))), "a trigger has no form: {triggers:?}");
        assert_eq!((tests.len(), tests.last()), (TEST_KINDS, Some(&(TEST_KINDS - 1))), "a test has no form: {tests:?}");
        assert_eq!((actions.len(), actions.last()), (ACTION_KINDS, Some(&(ACTION_KINDS - 1))), "an action has no form: {actions:?}");
        // A first word the tables don't have is refused, with the tables' words.
        for (bad, says) in [("frob 1 at 0 0 0", "unknown line \"frob\""), ("event 1 frob do wait 1", "an event is a box, cylinder, leave"), ("event 1 enter if frob 1 do wait 1", "isn't a test (flag, value, item"), ("event 1 enter do frob 1", "isn't an action (text, say")] {
            let (_, errors) = Edits::parse(&format!("{HEADER}\n{bad}\n"));
            assert!(errors.iter().any(|e| e.message.contains(says)), "{bad}: {errors:?}");
        }
        // A campaign's lines.
        for f in CAMPAIGN_FORMS {
            let (_, errors) = crate::campaign::Campaign::parse(&format!("{}\n{}\n", crate::campaign::HEADER, f.example));
            assert!(errors.is_empty(), "{}: {errors:?}", f.name);
        }
        let (_, errors) = crate::campaign::Campaign::parse(&format!("{}\nfrob 1\n", crate::campaign::HEADER));
        assert!(errors.iter().any(|e| e.message.contains("unknown line")));
        assert_eq!(STATUS_WORDS.to_vec(), STATUS_NAMES.map(|s| s.0).to_vec());
        for op in OP_WORDS {
            assert!(Edits::parse(&format!("{HEADER}\nevent 1 enter if money {op} 1 do wait 1\n")).1.is_empty(), "{op}");
        }
    }

    #[test]
    fn user_quests_read_write_and_check() {
        let text = "neo-rs level 1
point 1 at 10 0 10
add 2 item 98 at -5 0 5
quest 3 \"The Lost Key\" about \"Wymond lost his key.\" reward money 100 reward item 12 at 0 2 0
step 3 1 \"Find the key in the field\" marker 2 reward money 20
step 3 2 \"Bring it to Wymond ({keys} found)\" marker 1 reward item 7 2 reward flag 742
step 3 3 \"Talk to the guard\"
quest 4 \"Errand\" side
event 5 enter once do step \"The Lost Key\" 1
event 6 pickup 2 if step \"The Lost Key\" = 1 do step \"The Lost Key\" next; add keys 1
event 7 box at 10 0 10 size 4 4 4 if step \"The Lost Key\" >= 2 do step \"The Lost Key\" next; step \"The Lost Key\" 5; step \"Other\" next
event 8 enter if step \"Errand\" > 0 do done \"Errand\"
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Quest(q)) = edits.pieces.get(&3) else { panic!() };
        assert_eq!((q.name.as_str(), q.side, q.about.as_str()), ("The Lost Key", false, "Wymond lost his key."));
        assert_eq!(q.rewards, vec![Prize::Money(100), Prize::Item { id: 12, n: 1 }]);
        assert_eq!(q.place.at, [0.0, 2.0, 0.0]);
        assert_eq!(q.steps.len(), 3);
        assert_eq!(q.steps[&2], QuestStep { text: "Bring it to Wymond ({keys} found)".into(), marker: Some(1), rewards: vec![Prize::Item { id: 7, n: 2 }, Prize::Flag(742)], world: None });
        assert_eq!((q.step_after(0), q.step_after(1), q.step_after(3), q.done_step()), (Some(1), Some(2), None, 4));
        // Going from step 1 to done passes steps 1 to 3; from 2 to 3 only step 2.
        assert_eq!(q.passed(1, 4), vec![Prize::Money(20), Prize::Item { id: 7, n: 2 }, Prize::Flag(742)]);
        assert_eq!(q.passed(2, 3), vec![Prize::Item { id: 7, n: 2 }, Prize::Flag(742)]);
        assert!(q.passed(3, 2).is_empty());
        assert!(matches!(&edits.pieces[&4], Piece::Quest(q) if q.side && q.steps.is_empty()));
        let Some(Piece::Event(e)) = edits.pieces.get(&6) else { panic!() };
        assert_eq!(e.tests, vec![Test::Step { name: "The Lost Key".into(), op: Op::Eq, n: 1 }]);
        assert_eq!(e.actions[0], Action::Step { name: "The Lost Key".into(), to: None });
        // Written and read back the same.
        let again = Edits::parse(&edits.write()).0;
        assert_eq!(again, edits);
        assert!(edits.write().contains("step 3 2 \"Bring it to Wymond ({keys} found)\" marker 1 reward item 7 2 reward flag 742\n"));
        // The Inspector's settings line: the steps kept.
        assert_eq!(look_settings(&edits.pieces[&3]).unwrap(), "\"The Lost Key\" about \"Wymond lost his key.\" reward money 100 reward item 12 1");
        let Ok(Piece::Quest(n)) = with_look_settings(&edits.pieces[&3], "\"Lost Key\" side reward flag 5") else { panic!() };
        assert_eq!((n.name.as_str(), n.side, n.rewards.clone(), n.steps.len(), n.place.at), ("Lost Key", true, vec![Prize::Flag(5)], 3, [0.0, 2.0, 0.0]));
        assert_eq!(read_step_text("\"Go\" marker 1 reward money 5").unwrap(), QuestStep { text: "Go".into(), marker: Some(1), rewards: vec![Prize::Money(5)], world: None });
        // Part 124: a step done in another world, its marker that world's piece (not looked for here).
        let far = read_step_text("\"Fetch the hay\" in 91001 marker 30 reward money 5").unwrap();
        assert_eq!((far.world, far.marker), (Some(91001), Some(30)));
        assert_eq!(step_text(&far), "\"Fetch the hay\" in 91001 marker 30 reward money 5");
        let (_, problems) = check("neo-rs level 1\nquest 1 \"A\"\nstep 1 1 \"Hay\" in 91001 marker 30\nstep 1 2 \"Here\" in 91000\nevent 3 enter do step \"A\" 1\n", 91000, true);
        assert!(!problems.iter().any(|p| p.message.contains("no piece 30")), "{problems:?}");
        assert!(problems.iter().any(|p| !p.error && p.message.contains("says in 91000, which is this world")), "{problems:?}");
        assert!(read_step_text("\"Go\" reward gold 5").is_err());
        // Lines that can't be read.
        for (bad, says) in [("step 9 1 \"x\"", "no quest 9"), ("quest 9 \"\"", "some words"), ("quest 3 \"A\"\nstep 3 0 \"x\"", "numbered 1"), ("quest 3 \"A\"\nstep 3 1 \"x\"\nstep 3 1 \"y\"", "twice"), ("quest 3 \"A\" reward money 0", "1 NeoPoint")] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(errors.iter().any(|e| e.message.contains(says)), "{bad}: {errors:?}");
        }
        // The checker: a step past the last finishes (no word), a step the quest hasn't, a quest no level line makes, a
        // value never set, a quest never started with no steps.
        let (_, problems) = check(text, 91000, true);
        let has = |w: &str| problems.iter().any(|p| p.message.contains(w));
        assert!(has("{keys}") == false, "{problems:?}");
        assert!(has("quest \"Other\" on a step, but no quest line"), "{problems:?}");
        assert!(has("quest 4 has no steps"), "{problems:?}");
        assert!(has("quest 4 (\"Errand\") is never started"), "{problems:?}");
        assert!(!has("step 5"), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nquest 1 \"A\"\nstep 1 1 \"Go {far}\" marker 9\nstep 1 3 \"x\" marker 1\nquest 2 \"A\"\nevent 3 enter do step \"A\" 2\n", 91000, true);
        let has = |w: &str| problems.iter().any(|p| p.message.contains(w));
        assert!(has("there is no piece 9"), "{problems:?}");
        assert!(has("points to quest 1"), "{problems:?}");
        assert!(has("the name of quest 1"), "{problems:?}");
        assert!(has("{far}"), "{problems:?}");
        assert!(has("has no step 2"), "{problems:?}");
        // The flag browser's uses and notes.
        let u = edits.uses();
        assert_eq!(u.flags[&742], vec!["quest 3 step 2 gives it".to_string()]);
        assert_eq!(u.values["keys"], vec!["quest 3 step 2 shows it".to_string(), "event 6 adds to it".to_string()]);
        let notes = read_flag_notes("neo-rs flags 1\nflag 742 \"the key quest's end\"\nvalue keys \"keys found\"\nflag x \"bad\"\nflag 3 \" \"\n");
        assert_eq!(notes.flags, BTreeMap::from([(742, "the key quest's end".to_string())]));
        assert_eq!(notes.values, BTreeMap::from([("keys".to_string(), "keys found".to_string())]));
        assert_eq!(read_flag_notes(&flag_notes_text(&notes)), notes);
        // A saved game keeps a quest's step.
        let mut p = Progress::default();
        assert!(p.set_step("The Lost Key", 2, false));
        assert!(!p.set_step("The Lost Key", 4, true));
        assert_eq!((p.step("The Lost Key"), p.quest("The Lost Key"), p.step("None")), (4, QuestIs::Done, 0));
        p.set_quest("Plain", "Walk");
        let saved = Progress::write_slots(&[(1, p.clone())]);
        assert!(saved.contains("quest \"The Lost Key\" done \"\" step 4\n") && saved.contains("quest \"Plain\" active \"Walk\"\n"), "{saved}");
        assert_eq!(Progress::parse_slots(&saved).0, vec![(1, p)]);
        // The guide has the words.
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`quest ID", "`step QUEST", "`step \"NAME\" N", "`step \"NAME\" OP N", "`side`", "`about", "`reward", "`marker", "flags.txt"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn hud_signs_and_books_read_write_and_check() {
        let text = "neo-rs level 1
add 1 character 754 0 at 0 0 10
add 2 model 1023 5 at 4 0 4
book 3 12 at 0 0 6
book 4 88 at 5 0 6 size 3 2 3
sign 5 \"To the mill\\nThis way\" at -4 0 2 turn 90 0 0
sign 6 \"Ye olde shoppe\" on 2 reach 4 at 4 0 4 size 2 2 2
event 7 press \"Pull\" box at 0 0 -6 size 2 3 2 once do bar 1 \"Big Gelert\"; message \"Fight!\" 3; prompt l1 \"Guard\" 10; clock colour 200 40 40
event 8 press \"Push the lever\" cylinder at 0 0 -10 size 3 3 3 do bar off; message off; prompt l1 off; prompt cross \"Back\"; message \"{money} NP\"
event 9 enter do bar 2; message \"{gold}\"
sign 10 \"x\" on 1 at 0 0 0
event 11 enter do bar 1 \"A name that is much longer than thirty-one letters\"
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.pieces[&3], Piece::Book(BookStation { place: Place { at: [0.0, 0.0, 6.0], turn: [0.0; 3], size: BOOK_SIZE }, book: 12 }));
        assert!(matches!(&e.pieces[&4], Piece::Book(b) if b.book == 88 && b.place.size == [3.0, 2.0, 3.0]));
        let Piece::Sign(s) = &e.pieces[&5] else { panic!() };
        assert_eq!((s.text.as_str(), s.on, s.reach, s.place.turn[0], s.place.size), ("To the mill\nThis way", None, SIGN_REACH, 90.0, [1.0; 3]));
        assert!(matches!(&e.pieces[&6], Piece::Sign(s) if s.on == Some(2) && s.reach == 4.0 && s.place.size == [2.0; 3]));
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(x) => x.clone(),
            _ => panic!(),
        };
        assert_eq!((ev(7).trigger, ev(7).shape, ev(7).place.size), (Trigger::Press("Pull".into()), Shape::Box, [2.0, 3.0, 2.0]));
        assert!(ev(7).trigger.has_area());
        assert_eq!(
            ev(7).actions,
            vec![
                Action::Bar { id: Some(1), name: Some("Big Gelert".into()) },
                Action::Message { text: Some("Fight!".into()), seconds: 3.0 },
                Action::Prompt { button: 0, text: Some("Guard".into()), seconds: Some(10.0) },
                Action::Clock(ClockDo::Colour([200, 40, 40])),
            ]
        );
        assert_eq!(
            ev(8).actions,
            vec![
                Action::Bar { id: None, name: None },
                Action::Message { text: None, seconds: 0.0 },
                Action::Prompt { button: 0, text: None, seconds: None },
                Action::Prompt { button: 5, text: Some("Back".into()), seconds: None },
                Action::Message { text: Some("{money} NP".into()), seconds: MESSAGE_SECONDS },
            ]
        );
        assert_eq!(ev(8).shape, Shape::Cylinder);
        // Written back the same, and read again the same.
        let w = e.write();
        let again = Edits::parse(&w).0;
        assert_eq!(again.pieces, e.pieces);
        for line in [
            "book 3 12 at 0 0 6 size 2 3 2\n",
            "sign 5 \"To the mill\\nThis way\" at -4 0 2 turn 90 0 0\n",
            "sign 6 \"Ye olde shoppe\" on 2 reach 4 at 4 0 4 size 2 2 2\n",
            "event 7 press \"Pull\" box at 0 0 -6 size 2 3 2 once do bar 1 \"Big Gelert\"; message \"Fight!\" 3; prompt l1 \"Guard\" 10; clock colour 200 40 40\n",
            "do bar off; message off; prompt l1 off; prompt cross \"Back\"; message \"{money} NP\"\n",
        ] {
            assert!(w.contains(line), "{line}\n{w}");
        }
        // A book station is the game's kind-3 cylinder with flag word 0x0040 (SPEC-0035 6.1).
        let Piece::Book(b) = &e.pieces[&4] else { panic!() };
        let v = b.volume();
        assert!(crate::book::is_station(v.kind, v.flags));
        assert!(v.touches([5.0 + 2.4, 0.0, 6.0]) && !v.touches([5.0 + 2.6, 0.0, 6.0]));
        // The Inspector's settings.
        assert_eq!(look_settings(&e.pieces[&4]).as_deref(), Some("88"));
        assert_eq!(look_settings(&e.pieces[&6]).as_deref(), Some("\"Ye olde shoppe\" on 2 reach 4"));
        let Ok(Piece::Sign(x)) = with_look_settings(&e.pieces[&6], "\"Closed\" reach 2") else { panic!() };
        assert_eq!((x.text.as_str(), x.on, x.reach, x.place), ("Closed", None, 2.0, e.pieces[&6].place()));
        let Ok(Piece::Book(x)) = with_look_settings(&e.pieces[&4], "7") else { panic!() };
        assert_eq!((x.book, x.place), (7, e.pieces[&4].place()));
        // A sign is examined within its reach across and SIGN_UP up or down.
        let Piece::Sign(s) = &e.pieces[&5] else { panic!() };
        assert_eq!(s.near(Vec3::from([-4.0, 1.0, 4.5])), Some(2.5));
        assert_eq!(s.near(Vec3::from([-4.0, 0.0, 5.5])), None);
        assert_eq!(s.near(Vec3::from([-4.0, 3.5, 2.0])), None);
        // The checker: bar names a character or boss, a sign's on a model or scenery, a bar name over 31 letters.
        let (_, problems) = check(text, 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("event 9 shows the monster bar for 2, but piece 2 is a model"), "{problems:?}");
        assert!(said("sign 10 puts its words on 1, but piece 1 is a character"), "{problems:?}");
        assert!(said("event 11's bar name has 50 letters"), "{problems:?}");
        assert!(said("event 9's text shows {gold}"), "{problems:?}");
        assert!(!problems.iter().any(|q| q.message.starts_with("event 7") || q.message.starts_with("event 8") || q.message.starts_with("sign 5") || q.message.starts_with("sign 6")), "{problems:?}");
        assert_eq!((piece_word(&e.pieces[&3]), piece_word(&e.pieces[&5])), ("book", "sign"));
        // Wrong words.
        for bad in [
            "book 1 0",
            "book 1 89",
            "book 1",
            "sign 1 \"\"",
            "sign 1 \"a\" reach 0",
            "sign 1 words",
            "event 1 press \"\" box",
            "event 1 press \"a\" ramp",
            "event 1 press box",
            "event 1 enter do prompt x \"a\"",
            "event 1 enter do prompt l1",
            "event 1 enter do message \"a\" 100",
            "event 1 enter do clock colour 300 0 0",
            "event 1 enter do bar",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
    }

    #[test]
    fn minigames_read_write_and_check() {
        let text = "neo-rs level 1
start at 0 0 -30
add 1 model 1023 0 at 0 0 10
wheel 2 copy 758 model 1 at 0 0 6
point 3 at 0 0 60 turn 90 0 0
trial 4 limit 90 finish 3 at 0 0 20 size 6 4 2
add 5 item 98 at 5 0 5
add 6 character 754 0 at -5 0 5
point 7 at 10 0 10
point 8 at -10 0 10
find 9 things 5 6 spots 7 8 limit 60 at 0 0 1
add 10 model 909 4 at 3 0 30
add 11 model 909 4 at -3 0 30
targets 12 things 10 11 hits 2 at 0 0 30 size 12 4 6
add 13 character 754 1 at 20 0 0
delivery 14 33 count 2 from 6 to 13
trial 15 down limit 30 off at 0 0 -20
event 16 won 2 if score 2 >= 3 do money 50
event 17 lost 4 do text \"Too slow! {clock}\"
event 18 won 9 do clock off; game 12 start
event 19 enter do clock up 600; game 15 start
event 20 when if clock >= 30 and score 14 = 2 do clock stop; clock go; clock down 5; game 15 stop
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.pieces[&2], Piece::Game(Game { place: Place { at: [0.0, 0.0, 6.0], turn: [0.0; 3], size: WHEEL_SIZE }, kind: GameKind::Wheel { copy: 758, model: Some(1) }, off: false }));
        assert!(matches!(&e.pieces[&4], Piece::Game(Game { kind: GameKind::Trial { limit: 90, down: false, finish: Some(3) }, .. })));
        assert!(matches!(&e.pieces[&9], Piece::Game(Game { kind: GameKind::Find { limit: Some(60), .. }, place, .. }) if place.size == FIELD_SIZE));
        assert!(matches!(&e.pieces[&12], Piece::Game(Game { kind: GameKind::Targets { hits: 2, limit: None, .. }, place, .. }) if place.size == [12.0, 4.0, 6.0]));
        assert!(matches!(&e.pieces[&14], Piece::Game(Game { kind: GameKind::Delivery { item: 33, count: 2, from: Some(6), to: 13 }, .. })));
        assert!(matches!(&e.pieces[&15], Piece::Game(Game { kind: GameKind::Trial { limit: 30, down: true, finish: None }, off: true, place, .. }) if place.size == TRIAL_SIZE));
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(x) => x.clone(),
            _ => panic!(),
        };
        assert_eq!(ev(16).trigger, Trigger::Won(2));
        assert_eq!(ev(16).tests, vec![Test::Score { id: 2, op: Op::Ge, n: 3 }]);
        assert_eq!(ev(17).trigger, Trigger::Lost(4));
        assert_eq!(ev(18).actions, vec![Action::Clock(ClockDo::Off), Action::Game { id: 12, on: true }]);
        assert_eq!(ev(19).actions, vec![Action::Clock(ClockDo::Up(Some(600))), Action::Game { id: 15, on: true }]);
        assert_eq!(ev(20).actions, vec![Action::Clock(ClockDo::Stop), Action::Clock(ClockDo::Go), Action::Clock(ClockDo::Down(5)), Action::Game { id: 15, on: false }]);
        assert_eq!(ev(20).tests[0], Test::Clock { op: Op::Ge, s: 30 });
        // Written back the same, and read again the same.
        let w = e.write();
        assert_eq!(Edits::parse(&w).0.pieces, e.pieces, "{w}");
        for line in ["wheel 2 copy 758 model 1 at 0 0 6 size 6 4 6\n", "trial 4 limit 90 finish 3 at 0 0 20 size 6 4 2\n", "find 9 things 5 6 spots 7 8 limit 60 at 0 0 1 size 10 4 10\n", "targets 12 things 10 11 hits 2 at 0 0 30 size 12 4 6\n", "delivery 14 33 count 2 from 6 to 13\n", "trial 15 limit 30 down off at 0 0 -20 size 6 4 2\n"] {
            assert!(w.contains(line), "{line}{w}");
        }
        assert_eq!(look_settings(&e.pieces[&9]).as_deref(), Some("things 5 6 spots 7 8 limit 60"));
        let Ok(Piece::Game(g)) = with_look_settings(&e.pieces[&2], "copy 1358") else { panic!() };
        assert_eq!((g.kind, g.place.at), (GameKind::Wheel { copy: 1358, model: None }, [0.0, 0.0, 6.0]));
        assert!(with_look_settings(&e.pieces[&2], "copy 909").is_err());
        // The pieces' words, and what they name.
        assert_eq!(piece_word(&e.pieces[&12]), "targets");
        for bad in ["find 1 at 0 0 0", "delivery 1 33 from 2", "targets 1 things 2 hits 0", "trial 1 limit 0", "wheel 1 copy 1", "event 1 enter do clock sideways", "event 1 enter do game 2 go", "event 1 enter do clock down"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        let (_, problems) = check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nwheel 1 model 2\nadd 2 item 98\nfind 3 things 4 spots 5\nadd 4 model 909 4\nadd 6 item 7\nfind 7 things 6 spots 6 8 off\npoint 8\nevent 9 won 1 if score 2 > 1 do game 2 start\ndelivery 10 33 to 2\n", 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("wheel 1's model names 2, but piece 2 is an item"), "{problems:?}");
        assert!(said("find 3's things names 4, but piece 4 is a model"), "{problems:?}");
        assert!(said("find 3's spots names 5, but there is no piece 5"), "{problems:?}");
        assert!(said("find 7's spots names 6, but piece 6 is an item"), "{problems:?}");
        assert!(said("find 7 starts only by an action"), "{problems:?}");
        assert!(said("event 9 tests the score of 2, but piece 2 is an item"), "{problems:?}");
        assert!(said("event 9 starts or stops game 2"), "{problems:?}");
        assert!(!said("event 9 waits for game 1"), "{problems:?}");
        assert!(said("delivery 10's to names 2"), "{problems:?}");
        assert!(said("delivery 10 starts only by an action"), "{problems:?}");
        // A delivery's progress is saved.
        let mut pr = Progress::default();
        pr.games.insert((91000, 14), 2);
        let (slots, errors) = Progress::parse_slots(&Progress::write_slots(&[(7, pr.clone())]));
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(slots, vec![(7, pr)]);
    }

    #[test]
    fn digs_read_write_and_check() {
        let text = "neo-rs level 1
start at 0 0 -30
add 1 item 175 at 4 0 4
dig 2 880 3 item 55 2 map 1 at 10 0 10 turn 90 0 0
dig 3 886 1 money 4118 at -10 0 10
event 4 dug 2 if dig 3 held do map 3; text \"Found it\"
event 5 enter if dig 2 new do map 91001 7
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.pieces[&2], Piece::Dig(Dig { pack: 880, group: 3, place: Place { at: [10.0, 0.0, 10.0], turn: [90.0, 0.0, 0.0], size: [1.0; 3] }, reward: Reward::Item { id: 55, count: 2 }, map: Some(1) }));
        assert!(matches!(&e.pieces[&3], Piece::Dig(d) if d.reward == Reward::Money(4118) && d.map.is_none() && d.group == 1));
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(x) => x.clone(),
            _ => panic!(),
        };
        assert_eq!(ev(4).trigger, Trigger::Dug(2));
        assert_eq!(ev(4).tests, vec![Test::Dig { id: 3, is: DigIs::Held }]);
        assert_eq!(ev(4).actions[0], Action::Map { world: None, dig: 3 });
        assert_eq!(ev(5).tests, vec![Test::Dig { id: 2, is: DigIs::New }]);
        assert_eq!(ev(5).actions, vec![Action::Map { world: Some(91001), dig: 7 }]);
        // Written back the same, and read again the same.
        let w = e.write();
        assert_eq!(Edits::parse(&w).0.pieces, e.pieces, "{w}");
        for line in ["dig 2 880 3 item 55 2 map 1 at 10 0 10 turn 90 0 0\n", "dig 3 886 1 money 4118 at -10 0 10\n", "dug 2 if dig 3 held do map 3;", "do map 91001 7\n"] {
            assert!(w.contains(line), "{line}{w}");
        }
        assert_eq!(piece_word(&e.pieces[&2]), "dig");
        assert_eq!(look_settings(&e.pieces[&2]).as_deref(), Some("880 3 item 55 2 map 1"));
        let Ok(Piece::Dig(d)) = with_look_settings(&e.pieces[&3], "1091 0 item 174 1 map 1") else { panic!() };
        assert_eq!((d.pack, d.group, d.reward, d.map, d.place.at), (1091, 0, Reward::Item { id: 174, count: 1 }, Some(1), [-10.0, 0.0, 10.0]));
        for bad in ["dig 1 880", "dig 1 880 3 map", "event 1 enter do map", "event 1 enter if dig 2 sideways do heal", "event 1 dug do heal"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        let (_, problems) = check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nadd 1 item 98\ndig 2 880 3 map 1\ndig 3 880 3 map 4\nevent 5 dug 6 if dig 1 new do map 1; map 91000 8\npoint 6\ndig 7 880 3\n", 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("dig 2's map is added item 1, which isn't the game's Treasure Map"), "{problems:?}");
        assert!(said("dig 3's map names 4, but there is no piece 4"), "{problems:?}");
        assert!(said("event 5 waits for dig site 6 to be dug, but piece 6 is a point"), "{problems:?}");
        assert!(said("event 5 tests dig site 1, but piece 1 is an item"), "{problems:?}");
        assert!(said("event 5 gives the map of dig site 1, but piece 1 is an item"), "{problems:?}");
        assert!(said("event 5 gives the map of dig site 8, but there is no piece 8"), "{problems:?}");
        assert!(said("dig 7 has no map in this world"), "{problems:?}");
        assert!(!said("dig 2 has no map"), "{problems:?}");
        let (_, problems) = check("neo-rs level 1
add 1 item 175
", 91000, true);
        assert!(problems.iter().any(|q| q.message.contains("item 1 is a Treasure Map, but no dig names it")), "{problems:?}");
        // Copied and pasted, the map item, the dig's events and this world's map actions follow their new ids.
        let mut copied = crate::prefab::Copied { from: 91000, ..Default::default() };
        for id in [1, 2, 4] {
            copied.pieces.insert(id, e.pieces[&id].clone());
        }
        let mut into = Edits::default();
        into.pieces.insert(1, Piece::Point(Point { place: Place::default(), sound: None }));
        let ids = copied.paste(&mut into, 91002, [0.0; 3]);
        assert_eq!(ids, vec![2, 3, 4]);
        assert!(matches!(&into.pieces[&3], Piece::Dig(d) if d.map == Some(2)), "{:?}", into.pieces[&3]);
        assert!(matches!(&into.pieces[&4], Piece::Event(x) if x.trigger == Trigger::Dug(3) && x.actions[0] == Action::Map { world: None, dig: 3 }), "{:?}", into.pieces[&4]);
        // Its progress is saved: maps held, items taken and the once-per-area items of the user's worlds.
        let mut pr = Progress::default();
        pr.maps.insert((91000, 2));
        pr.taken.insert((91000, 1));
        pr.stats.insert((91001, 19));
        let (slots, errors) = Progress::parse_slots(&Progress::write_slots(&[(9, pr.clone())]));
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(slots, vec![(9, pr)]);
    }

    #[test]
    fn petpets_and_shrines_read_write_and_check() {
        let text = "neo-rs level 1
start at 0 0 0
add 1 character 534 0 at 0 0 12
add 2 character 539 0 at 4 0 20
add 3 character 539 0 at -4 0 20
shrine 4 need 2 hold 20 25 at 0 0 24
event 5 petpet do set fed 1
event 6 petpet 0 if petpet 0 and petpet any do text \"A petpet\"
event 7 when once if petpet none do set none 1
event 8 won 4 if score 4 >= 2 do set shrine 1
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(x) => x.clone(),
            _ => panic!(),
        };
        assert_eq!(ev(5).trigger, Trigger::Petpet(None));
        assert_eq!(ev(6).trigger, Trigger::Petpet(Some(0)));
        assert_eq!(ev(6).tests, vec![Test::Petpet(Some(0)), Test::Petpet(Some(PET_ANY))]);
        assert_eq!(ev(7).tests, vec![Test::Petpet(None)]);
        let Piece::Game(g) = &e.pieces[&4] else { panic!() };
        assert_eq!(g.kind, GameKind::Shrine { need: 2, hold: (20.0, 25.0) });
        assert_eq!((g.place.at, g.place.size, g.off), ([0.0, 0.0, 24.0], SHRINE_SIZE, false));
        let (centre, l) = GameKind::shrine_zone(&g.place);
        assert_eq!(centre, [0.0, 0.0, 24.0]);
        assert!((l - 27.04).abs() < 1e-3, "{l}");
        assert_eq!(piece_word(&e.pieces[&4]), "shrine");
        assert_eq!(look_settings(&e.pieces[&4]).as_deref(), Some("need 2 hold 20 25"));
        let Ok(Piece::Game(x)) = with_look_settings(&e.pieces[&4], "off") else { panic!() };
        assert_eq!((x.kind, x.off, x.place.at), (GameKind::Shrine { need: SHRINE_NEED, hold: SHRINE_HOLD }, true, [0.0, 0.0, 24.0]));
        // Written back the same, and read again the same.
        let w = e.write();
        assert_eq!(Edits::parse(&w).0.pieces, e.pieces, "{w}");
        for line in ["shrine 4 need 2 hold 20 25 at 0 0 24 size 10.4 4 10.4\n", "event 5 petpet do", "event 6 petpet 0 if petpet 0 and petpet any do", "if petpet none do"] {
            assert!(w.contains(line), "{line}{w}");
        }
        for bad in ["event 1 enter if petpet do heal", "event 1 enter if petpet some do heal", "event 1 enter if petpet 12 do heal", "event 1 petpet 10 do heal", "shrine 1 need 0", "shrine 1 need 21", "shrine 1 hold 30 20", "shrine 1 hold 0 5"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        let (_, problems) = check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nadd 1 character 539 0\nshrine 2\nshrine 3 off size 8 4 6\nevent 4 petpet 2 if petpet 8 do heal\nevent 5 won 3 do heal\n", 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("event 4 waits for a kind 2 petpet to join, but none ever does"), "{problems:?}");
        assert!(said("event 4 tests for a kind 8 petpet, but the hero never has one"), "{problems:?}");
        assert!(said("shrine 3 and shrine 2 are in one world"), "{problems:?}");
        assert!(!said("shrine 2 and shrine 3"), "{problems:?}");
        assert!(said("shrine 3's zone is a disc as wide as its area (8), not its depth (6)"), "{problems:?}");
        assert!(said("shrine 2 needs 4 Mortogs to hold, but the world has 1 of package 539"), "{problems:?}");
        assert!(said("shrine 3 starts only by an action"), "{problems:?}");
        // Copied and pasted, the events follow the shrine's new id.
        let mut copied = crate::prefab::Copied { from: 91000, ..Default::default() };
        for id in [4, 8] {
            copied.pieces.insert(id, e.pieces[&id].clone());
        }
        let mut into = Edits::default();
        into.pieces.insert(4, Piece::Point(Point { place: Place::default(), sound: None }));
        let ids = copied.paste(&mut into, 91002, [0.0; 3]);
        assert_eq!(ids, vec![5, 6]);
        assert!(matches!(&into.pieces[&6], Piece::Event(x) if x.trigger == Trigger::Won(5) && x.tests == vec![Test::Score { id: 5, op: Op::Ge, n: 2 }]), "{:?}", into.pieces[&6]);
    }

    #[test]
    fn cutscene_actions_and_animation_names_read_write_and_check() {
        let text = "neo-rs level 1
camera 1 at 0 5 -10
camera 2 at 5 5 -10 turn -30 10 0
camera 3 at 10 4 0 turn -90 0 0
add 4 character 754 0 at 0 0 4
add 5 model 909 4 at 3 0 3
event 6 enter do letterbox on 0.5 wait; fade in 1 white; camera 1 look 4; track 1 2 2 1.5 3 look 5; anim 4 wave wait; anim hero cheer loop; shake 1.5 2; fade out 0.7 rgb 62 3 73 wait; letterbox off 0; camera 2 look; ride 7 3 look 4; anim 4 stop; anim 4 3
animname hero cheer 162
animname 4 wave 12
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Event(e)) = edits.pieces.get(&6) else { panic!() };
        assert_eq!(
            e.actions,
            vec![
                Action::Letterbox { on: true, seconds: 0.5, wait: true },
                Action::Fade { out: false, seconds: 1.0, colour: [255; 3], wait: false },
                Action::Camera { id: 1, look: true, at: Some(4) },
                Action::Track { keys: vec![(0.0, 1), (2.0, 2), (1.5, 3)], look: true, at: Some(5) },
                Action::Anim { who: Some(4), anim: Clip::Named("wave".into()), looped: false, wait: true },
                Action::Anim { who: None, anim: Clip::Named("cheer".into()), looped: true, wait: false },
                Action::Shake { seconds: 1.5, strength: 2.0 },
                Action::Fade { out: true, seconds: 0.7, colour: [62, 3, 73], wait: true },
                Action::Letterbox { on: false, seconds: 0.0, wait: false },
                Action::Camera { id: 2, look: true, at: None },
                Action::Ride { path: 7, seconds: 3.0, up: RIDE_UP, look: true, at: Some(4) },
                Action::Anim { who: Some(4), anim: Clip::Stop, looped: false, wait: false },
                Action::Anim { who: Some(4), anim: Clip::Number(3), looped: false, wait: false },
            ]
        );
        assert_eq!(edits.anim_names.get(&(Some(4), "wave".to_string())), Some(&12));
        assert_eq!(Clip::Named("cheer".into()).number(&edits.anim_names, None), Some(162));
        assert_eq!(Clip::Named("cheer".into()).number(&edits.anim_names, Some(4)), None);
        // Written back the same, and read again the same.
        let written = edits.write();
        assert!(written.contains("do letterbox on 0.5 wait; fade in 1 white; camera 1 look 4; track 1 2 2 1.5 3 look 5; anim 4 wave wait; anim hero cheer loop; shake 1.5 2; fade out 0.7 rgb 62 3 73 wait; letterbox off 0; camera 2 look; ride 7 3 look 4; anim 4 stop; anim 4 3\n"), "{written}");
        assert!(written.ends_with("animname hero cheer 162\nanimname 4 wave 12\n"), "{written}");
        let again = Edits::parse(&written).0;
        assert_eq!((again.pieces, again.anim_names), (edits.pieces.clone(), edits.anim_names.clone()));
        assert_eq!(action_from_text("fade out"), Ok(Action::Fade { out: true, seconds: FADE_DEFAULT, colour: [0; 3], wait: false }));
        assert!(action_from_text("fade out 1 extra").is_err());
        // The checker: the ride's path is missing; a name no line gives; a look at a camera; a track through a missing
        // camera; a name for a model's animation.
        let (_, problems) = check(&format!("{text}event 8 enter do anim 4 bow; camera 1 look 2; track 1 2 9\nanimname 5 spin 1\n"), 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.error && q.message.contains(p));
        assert!(said("event 6 rides along path 7"), "{problems:?}");
        assert!(said("event 8 plays the animation called bow of 4, but nothing gives it that name"), "{problems:?}");
        assert!(said("event 8's camera looks at 2, but piece 2 is a camera"), "{problems:?}");
        assert!(said("event 8's track goes through camera 9, but there is no piece 9"), "{problems:?}");
        assert!(said("animname 5 spin names an animation of piece 5, which isn't an added character"), "{problems:?}");
        assert!(!problems.iter().any(|q| q.message.contains("called wave") || q.message.contains("called cheer")), "{problems:?}");
        // Wrong words.
        for bad in [
            "event 1 enter do fade sideways",
            "event 1 enter do fade out 99",
            "event 1 enter do fade out 1 rgb 300 0 0",
            "event 1 enter do letterbox maybe",
            "event 1 enter do shake 0",
            "event 1 enter do shake 1 50",
            "event 1 enter do track 1",
            "event 1 enter do track 1 0.05 2",
            "event 1 enter do anim hero loop",
            "animname hero stop 3",
            "animname hero 3x 4",
            "animname hero a 1000",
            "animname 9 a 1",
            "animname hero a 1\nanimname hero a 2",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
    }

    #[test]
    fn chains_chest_cameras_and_breaks_read_write_and_check() {
        let text = "neo-rs level 1
camera 1 at 0 5 -10
breakable 2 909 3 at 0 0 0
breakable 3 909 4 once after 2 at 1 0 0
breakable 4 909 5 money 5 after 3 at 2 0 0
chest 5 951 0 camera 1 at 4 0 0
chest 6 951 0 key 7 camera off at 6 0 0
chest 7 951 0 camera own at 8 0 0
chest 9 951 0 camera 1 1 at 9 0 0
event 8 broken 4 do break 2; text \"All gone\"
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(edits.pieces[&2], Piece::Breakable(b) if b.after.is_none() && !b.once));
        assert!(matches!(edits.pieces[&3], Piece::Breakable(b) if b.after == Some(2) && b.once));
        assert!(matches!(edits.pieces[&4], Piece::Breakable(b) if b.after == Some(3) && b.reward == Reward::Money(5)));
        assert!(matches!(edits.pieces[&5], Piece::Chest(c) if c.shot == ChestShot::Cameras(1, None)));
        assert!(matches!(edits.pieces[&6], Piece::Chest(c) if c.shot == ChestShot::Off && c.key == 7));
        assert!(matches!(edits.pieces[&7], Piece::Chest(c) if c.shot == ChestShot::Own));
        assert!(matches!(edits.pieces[&9], Piece::Chest(c) if c.shot == ChestShot::Cameras(1, Some(1))));
        let Some(Piece::Event(e8)) = edits.pieces.get(&8) else { panic!() };
        assert_eq!(e8.trigger, Trigger::Broken(4));
        assert_eq!(e8.actions, vec![Action::Break(2), Action::Text("All gone".into())]);
        // Written back as read; a chest's own cameras aren't written.
        let w = edits.write();
        assert!(w.contains("breakable 3 909 4 once after 2 at"), "{w}");
        assert!(w.contains("chest 6 951 0 key 7 camera off at"), "{w}");
        assert!(w.contains("chest 9 951 0 camera 1 1 at"), "{w}");
        assert!(w.contains("event 8 broken 4 do break 2;"), "{w}");
        assert!(!w.contains("camera own"), "{w}");
        assert_eq!(Edits::parse(&w).0, edits);
        let (_, problems) = check(text, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:#?}");
        // A broken event runs when its breakable breaks, not another.
        let mut run = EventRun::default();
        assert!(run.step([(8, e8)], [0.0; 3], &[], |_, _| true).is_empty());
        assert!(run.step([(8, e8)], [0.0; 3], &[Happening::Broken(3)], |_, _| true).is_empty());
        assert_eq!(run.step([(8, e8)], [0.0; 3], &[Happening::Broken(4)], |_, _| true), vec![8]);
        // Chains that come back round, a breakable after itself or after nothing, a chest's camera that isn't one, and
        // events that name what isn't a breakable.
        let bad = "neo-rs level 1
breakable 1 909 3 after 2 at 0 0 0
breakable 2 909 3 after 1 at 0 0 0
breakable 3 909 3 after 3 at 0 0 0
breakable 4 909 3 after 9 at 0 0 0
chest 5 951 0 camera 1 6 at 0 0 0
camera 6 at 0 0 0
event 7 broken 5 do break 6
";
        let (_, problems) = check(bad, 91000, true);
        let has = |line: usize, words: &str| problems.iter().any(|p| p.line == line && p.error && p.message.contains(words));
        assert!(has(2, "comes back round"), "{problems:#?}");
        assert!(has(3, "comes back round"), "{problems:#?}");
        assert!(has(4, "after itself"), "{problems:#?}");
        assert!(has(5, "there is no piece 9"), "{problems:#?}");
        assert!(has(6, "camera 1, but piece 1 is a breakable"), "{problems:#?}");
        assert!(!problems.iter().any(|p| p.message.contains("camera 6")), "{problems:#?}");
        assert!(has(8, "waits for breakable 5"), "{problems:#?}");
        assert!(has(8, "breaks 6"), "{problems:#?}");
    }

    #[test]
    fn timers_counters_and_anims_read_write_and_check() {
        let text = "neo-rs level 1
add 1 character 910 3 at 0 0 5
event 2 enter do timer clock 30 repeat; counter coins \"Coins\" of 10; counter clock \"Time\"; anim 1 5 loop; anim hero 162 wait
event 3 timer clock do anim 1 stop; timer clock off; counter coins off
event 4 timer never do anim 9 2
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Event(e)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!(
            e.actions,
            vec![
                Action::Timer { name: "clock".into(), seconds: Some(30.0), repeat: true },
                Action::Counter { name: "coins".into(), label: Some("Coins".into()), of: Some(10), shown: Shown::List },
                Action::Counter { name: "clock".into(), label: Some("Time".into()), of: None, shown: Shown::List },
                Action::Anim { who: Some(1), anim: Clip::Number(5), looped: true, wait: false },
                Action::Anim { who: None, anim: Clip::Number(162), looped: false, wait: true },
            ]
        );
        let Some(Piece::Event(e)) = edits.pieces.get(&3) else { panic!() };
        assert_eq!(e.trigger, Trigger::Timer("clock".into()));
        assert_eq!(
            e.actions,
            vec![
                Action::Anim { who: Some(1), anim: Clip::Stop, looped: false, wait: false },
                Action::Timer { name: "clock".into(), seconds: None, repeat: false },
                Action::Counter { name: "coins".into(), label: None, of: None, shown: Shown::List },
            ]
        );
        let (again, errors) = Edits::parse(&edits.write());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(again, edits);
        let (_, problems) = check(text, 909, false);
        assert!(problems.iter().any(|p| p.message.contains("waits for timer never")), "{problems:#?}");
        assert!(problems.iter().any(|p| p.message.contains("animates 9")), "{problems:#?}");
        // A timer of no time is refused.
        assert!(!Edits::parse("neo-rs level 1\nevent 1 enter do timer t 0\n").1.is_empty());
        let mut run = EventRun::default();
        let Some(Piece::Event(e3)) = edits.pieces.get(&3) else { panic!() };
        let feet = [0.0, 0.0, 0.0];
        assert!(run.step([(3, e3)], feet, &[], |_, _| true).is_empty());
        assert_eq!(run.step([(3, e3)], feet, &[Happening::Timer("clock".into())], |_, _| true), vec![3]);
    }

    #[test]
    fn point_sounds_and_rides_read_write_and_check() {
        let text = "neo-rs level 1
point 1 at 0 0 5 turn 0 0 0 sound 12 radius 30 inner 5 volume 0.5
point 2 at 1 0 5 turn 0 0 0 sound 3 radius 10
path 3 dirt width 2 points 0 0 0 10 0 0 10 0 10
event 4 enter once do ride 3 4; ride 3 2.5 up 6 look; ride 1 3
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Point(p)) = edits.pieces.get(&1) else { panic!() };
        assert_eq!(p.sound, Some(PointSound { cue: 12, bank: None, radius: 30.0, inner: 5.0, volume: 0.5 }));
        let Some(Piece::Point(p)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!(p.sound, Some(PointSound { cue: 3, bank: None, radius: 10.0, inner: 0.0, volume: 1.0 }));
        let Some(Piece::Event(e)) = edits.pieces.get(&4) else { panic!() };
        assert_eq!(
            e.actions,
            vec![
                Action::Ride { path: 3, seconds: 4.0, up: RIDE_UP, look: false, at: None },
                Action::Ride { path: 3, seconds: 2.5, up: 6.0, look: true, at: None },
                Action::Ride { path: 1, seconds: 3.0, up: RIDE_UP, look: false, at: None },
            ]
        );
        let (again, errors) = Edits::parse(&edits.write());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(again, edits);
        let (_, problems) = check(text, 909, false);
        assert!(problems.iter().any(|p| p.message.contains("rides along path 1")), "{problems:#?}");
        // A sound needs a radius; the typed form reads the same.
        assert!(!Edits::parse("neo-rs level 1\npoint 1 at 0 0 0 sound 4\n").1.is_empty());
        assert_eq!(point_sound_from_text("12 radius 30 inner 5 volume 0.5"), Ok(Some(PointSound { cue: 12, bank: None, radius: 30.0, inner: 5.0, volume: 0.5 })));
        assert_eq!(point_sound_from_text(" "), Ok(None));
    }

    #[test]
    fn sounds_hazes_and_moves_read_write_and_check() {
        let text = "neo-rs level 1
name \"Mist\"
ground grass
sky 1
light 909
haze 120 130 140 0.5 depth 900000 tint 255 200 100 0.25
add 1 model 909 4 at 0 0 5
point 2 at 0 3 5 turn 90 0 0
event 3 enter once do sound 7 2; sound 8; haze off; haze 909; move 1 2 2.5 wait; move 1 2; move 2 2 0; sound 5 9
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let level = edits.level.clone().unwrap();
        assert_eq!(level.light, Some(909));
        assert_eq!(level.haze, Some(Haze::Own { colour: [120, 130, 140], strength: 0.5, depth: 900000.0, tint: [255, 200, 100], tint_strength: 0.25 }));
        let Some(Piece::Event(e)) = edits.pieces.get(&3) else { panic!() };
        assert_eq!(
            e.actions,
            vec![
                Action::Sound { cue: 7, at: Some(2), bank: None },
                Action::Sound { cue: 8, at: None, bank: None },
                Action::Haze(Haze::Off),
                Action::Haze(Haze::From(909)),
                Action::Move { id: 1, point: 2, seconds: 2.5, wait: true },
                Action::Move { id: 1, point: 2, seconds: 1.0, wait: false },
                Action::Move { id: 2, point: 2, seconds: 0.0, wait: false },
                Action::Sound { cue: 5, at: Some(9), bank: None },
            ]
        );
        // Written and read back the same.
        let (again, errors) = Edits::parse(&edits.write());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(again, edits);
        // Moving a point, or to a point that isn't one, is a problem.
        let (_, problems) = check(text, 909, false);
        let has = |w: &str| problems.iter().any(|p| p.message.contains(w));
        assert!(has("moves 2") && has("point 9"), "{problems:#?}");
        // A world haze can't be off, and strengths are 0 to 1.
        assert!(!Edits::parse("neo-rs level 1\nhaze off\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nhaze 1 2 3 4\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nhaze 300 2 3 0.5\n").1.is_empty());
    }

    #[test]
    fn cutscene_moves_read_write_and_check() {
        let text = "neo-rs level 1
add 2 character 914 0 at 0 0 5
point 3 at 4 0 4 turn 90 0 0
add 4 item 153 at 1 0 1
event 5 enter do walk 2 3 wait; face 2 hero; walk hero 3; face hero 2; place 2 3
event 6 enter do walk 4 3; place 2 9; face hero 7
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Event(ev)) = e.pieces.get(&5) else { panic!() };
        assert_eq!(
            ev.actions,
            vec![
                Action::Walk { who: Some(2), point: 3, wait: true },
                Action::Face { who: Some(2), at: None },
                Action::Walk { who: None, point: 3, wait: false },
                Action::Face { who: None, at: Some(2) },
                Action::Place { id: 2, point: 3 },
            ]
        );
        let again = e.write();
        assert!(again.contains("do walk 2 3 wait; face 2 hero; walk hero 3; face hero 2; place 2 3"), "{again}");
        assert_eq!(Edits::parse(&again).0, e);
        let (_, problems) = check(text, 909, false);
        let has = |word: &str| problems.iter().any(|p| p.line == 6 && p.message.contains(word));
        assert!(has("moves or turns 4") && has("point 9") && has("moves or turns 7"), "{problems:#?}");
        assert!(problems.iter().all(|p| p.line != 5), "{problems:#?}");
    }

    #[test]
    fn locked_chests_and_townsfolk_read_and_write() {
        let text = "neo-rs level 1
chest 4 757 1 money 25 key 120 at 0 0 0
chest 9 947 3 at 2 0 0
event 5 locked 4 do text \"Find the key.\"
event 6 talk town \"Mayor Bob\" do text \"Hi\"
event 7 locked 9 do heal
event 8 talk town \"\" do heal
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(matches!(&e.pieces[&4], Piece::Chest(c) if c.key == 120 && c.reward == Reward::Money(25)));
        assert!(matches!(&e.pieces[&9], Piece::Chest(c) if c.key == 0));
        assert!(matches!(&e.pieces[&5], Piece::Event(ev) if ev.trigger == Trigger::Locked(4)));
        assert!(matches!(&e.pieces[&6], Piece::Event(ev) if ev.trigger == Trigger::Town("Mayor Bob".into())));
        let again = e.write();
        assert!(again.contains("chest 4 757 1 money 25 key 120"), "{again}");
        assert!(again.contains("event 6 talk town \"Mayor Bob\""), "{again}");
        assert!(again.contains("event 5 locked 4"), "{again}");
        assert_eq!(Edits::parse(&again).0, e);
        // The checker: a locked event on a chest with no key, and townsfolk in the user's own worlds.
        let (_, problems) = check(text, 91000, true);
        let has = |line: usize, word: &str| problems.iter().any(|p| p.line == line && p.message.contains(word));
        assert!(has(6, "has no key") && !has(4, "has no key"), "{problems:#?}");
        assert!(has(5, "your own worlds have no townsfolk"), "{problems:#?}");
        assert!(problems.iter().all(|p| p.line != 3), "{problems:#?}");
        // The run: a talk with the townsfolk sets off the event naming them; a locked chest its locked events.
        let mut run = EventRun::default();
        let events: Vec<(u32, &Event)> = e.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(ev) = p { Some((id, ev)) } else { None }).collect();
        let ids = run.step(events.iter().copied(), [0.0; 3], &[Happening::Town("Mayor Bob".into()), Happening::Locked(4)], |_, _| true);
        assert_eq!(ids, vec![5, 6]);
    }

    #[test]
    fn check_finds_what_a_level_gets_wrong() {
        let text = "neo-rs level 1
name \"Check\"
start at 0 0 0
add 2 character 914 0 at 0 0 5 walks 3
add 3 item 135 at 0 0 9
add 3 item 136 at 0 0 10
event 4 talk 3 do say \"A\" \"Hi\"; camera 9; show 4; done \"Q\"; text \"{coins} coins\"
event 5 when if quest \"Q\" active and value coins >= 3 do heal
water 6 deep back 7 at 0 0 0 size 2 1 2
camera 8 at 900 0 0
door 10 go 91000 11 at 0 0 0 size 3 4 1
hill 12 round at 0 0 0 size 4 2 4
bogus 13
";
        let (_, problems) = check(text, 91000, true);
        let has = |line: usize, error: bool, words: &str| problems.iter().any(|p| p.line == line && p.error == error && p.message.contains(words));
        assert!(has(6, true, "id 3 is already used on line 5"), "{problems:#?}");
        assert!(has(4, true, "walks path 3, but piece 3 is an item"), "{problems:#?}");
        assert!(has(7, true, "waits for character 3, but piece 3 is an item"), "{problems:#?}");
        assert!(has(7, true, "uses camera 9, but there is no piece 9"), "{problems:#?}");
        assert!(has(7, true, "shows or hides 4, but piece 4 is an event"), "{problems:#?}");
        assert!(has(7, false, "finishes quest \"Q\", which no event starts"), "{problems:#?}");
        assert!(has(7, false, "shows {coins}"), "{problems:#?}");
        assert!(has(8, false, "tests quest \"Q\""), "{problems:#?}");
        assert!(has(8, false, "tests value coins"), "{problems:#?}");
        assert!(has(9, true, "back to point 7, but there is no piece 7"), "{problems:#?}");
        assert!(has(10, false, "off the floor"), "{problems:#?}");
        assert!(has(11, true, "point 11 of this world, but there is no piece 11"), "{problems:#?}");
        assert!(has(13, true, "unknown line"), "{problems:#?}");
        // A hill only warns in a disc world; a good level has nothing to say.
        assert!(check(text, 909, false).1.iter().any(|p| p.line == 12 && !p.error && p.message.contains("disc")));
        let good = "neo-rs level 1\nstart at 0 0 0\ncamera 1 at 0 5 -10 turn 0 20 0\npoint 2 at 0 0 20\nevent 3 enter do quest \"Q\" \"Go\"; camera 1; set n 1; text \"{n}\"\nevent 4 when if quest \"Q\" active and value n >= 1 do done \"Q\"; go 91000 2\n";
        assert_eq!(check(good, 91000, true).1, Vec::new());
    }

    #[test]
    fn a_copy_of_disc_scenery_reads_and_writes() {
        let (e, errors) = Edits::parse("neo-rs level 1\nadd 1 scenery 909 0 6320 3 at 1 2 3 turn 90 0 0\n");
        assert_eq!(errors, vec![]);
        let Some(Piece::Added(a)) = e.pieces.get(&1) else { panic!("{:?}", e.pieces) };
        assert_eq!(a.thing, Thing::Scenery { pack: 909, tree: 0, leaf: 6320, piece: 3 });
        assert_eq!(a.place.at, [1.0, 2.0, 3.0]);
        assert_eq!(piece_word(&e.pieces[&1]), "scenery");
        let again = Edits::parse(&e.write()).0;
        assert_eq!(again.pieces, e.pieces);
        assert!(!Edits::parse("neo-rs level 1\nadd 1 scenery 909 0 6320 at 0 0 0\n").1.is_empty(), "the piece's number is needed");
        // Every piece near a point.
        let (e, errors) = Edits::parse("neo-rs level 1\nadd 2 scenery 934 near -1264.9 1146.5 7.5 at 4 0 5\n");
        assert_eq!(errors, vec![]);
        let Some(Piece::Added(a)) = e.pieces.get(&2) else { panic!("{:?}", e.pieces) };
        assert_eq!(a.thing, Thing::SceneryNear { pack: 934, at: [-1264.9, 1146.5], radius: 7.5, walls: None });
        assert_eq!(Edits::parse(&e.write()).0.pieces, e.pieces);
        // With the footprint of the building it copies (its walls taken from a bigger piece).
        let (e, errors) = Edits::parse("neo-rs level 1\nadd 2 scenery 1023 near 127.16 355.8 10.79 walls 17.58 12.02 46 at 4 0 5\n");
        assert_eq!(errors, vec![]);
        let Some(Piece::Added(a)) = e.pieces.get(&2) else { panic!("{:?}", e.pieces) };
        assert_eq!(a.thing, Thing::SceneryNear { pack: 1023, at: [127.16, 355.8], radius: 10.79, walls: Some([17.58, 12.02, 46.0]) });
        assert!(e.write().contains("scenery 1023 near 127.16 355.8 10.79 walls 17.58 12.02 46 at 4 0 5"), "{}", e.write());
        assert!(!Edits::parse("neo-rs level 1\nadd 2 scenery 1023 near 0 0 5 walls 0 4 0 at 0 0 0\n").1.is_empty(), "no footprint");
        assert!(!Edits::parse("neo-rs level 1\nadd 2 scenery 934 near 0 0 500 at 0 0 0\n").1.is_empty(), "too far round");
    }

    #[test]
    fn a_model_is_solid_its_own_way_a_box_or_not_at_all() {
        let text = "neo-rs level 1
add 1 model 909 4 at 1 2 3
add 2 model 909 4 at 0 0 0 solid off
add 3 scenery 909 0 6320 3 at 0 0 0 turn 90 0 0 size 2 2 2 solid box hide
add 4 scenery 934 near 1 2 5 at 0 0 0 solid box
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let solid = |id: u32| match &e.pieces[&id] {
            Piece::Added(a) => a.solid,
            p => panic!("{p:?}"),
        };
        // Left out, as in every file written before the word: the model's own.
        assert_eq!((solid(1), solid(2), solid(3), solid(4)), (Collide::Own, Collide::Off, Collide::Box, Collide::Box));
        assert!(matches!(&e.pieces[&3], Piece::Added(a) if a.hidden));
        let again = e.write();
        assert!(again.contains("add 1 model 909 4 at 1 2 3\n"), "{again}");
        assert!(again.contains("add 2 model 909 4 solid off\n"), "{again}");
        assert!(again.contains(" size 2 2 2 solid box hide\n"), "{again}");
        assert_eq!(Edits::parse(&again), (e.clone(), vec![]));
        // Only models and scenery, and only the three ways.
        let (_, errors) = Edits::parse("neo-rs level 1\nadd 2 character 910 3 at 0 0 0 solid box\n");
        assert!(errors.iter().any(|x| x.message.contains("only a model or scenery")), "{errors:?}");
        let (_, errors) = Edits::parse("neo-rs level 1\nadd 2 model 909 4 solid yes\n");
        assert!(errors.iter().any(|x| x.message.contains("own, box or off")), "{errors:?}");
    }

    #[test]
    fn a_drawn_box_stands_round_the_points_where_they_are_put() {
        // Points from (-1, 0, -2) to (3, 4, 2) in their own frame, put at (10, 5, 0) twice their size, turned a
        // quarter (their +x runs along -z).
        let place = Place { at: [10.0, 5.0, 0.0], turn: [90.0, 0.0, 0.0], size: [2.0; 3] };
        let s = drawn_box(&place, [-1.0, 0.0, -2.0], [3.0, 4.0, 2.0]);
        assert_eq!((s.shape, s.invisible, s.place.turn), (Shape::Box, true, [90.0, 0.0, 0.0]));
        assert_eq!(s.place.size, [8.0, 8.0, 8.0]);
        // The bottom's middle is (1, 0, 0) in the frame, 2 along +x, which is -z after the turn.
        let close = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4);
        assert!(close(s.place.at, [10.0, 5.0, -2.0]), "{:?}", s.place.at);
        // The hero stands on its top, 8 up, over the middle, and not beside it.
        assert!(s.top(10.0, -2.0, 100.0).is_some_and(|(h, _)| (h - 13.0).abs() < 1e-3));
        assert!(s.top(10.0, 3.0, 100.0).is_none());
    }

    #[test]
    fn reads_every_kind_of_line() {
        let (e, errors) = Edits::parse(SAMPLE);
        assert_eq!(errors, vec![]);
        assert_eq!(e.level, Some(NewLevel { name: "Reed \"field\" west".into(), ground: 2, sky: 3, ..NewLevel::default() }));
        assert_eq!(e.start.unwrap().turn, [180.0, 0.0, 0.0]);
        assert_eq!(e.objects[&12].place.unwrap().at, [10.5, 0.0, -3.25]);
        assert!(!e.objects[&12].hidden);
        assert_eq!(e.objects[&13], ObjectEdit { place: None, hidden: true });
        let k = SceneryKey { tree: 0, leaf: 6320, piece: 3 };
        assert_eq!(e.scenery[&k].place.unwrap().at, [-1850.0, 41.0, 1120.0]);
        assert_eq!(e.scenery[&SceneryKey { tree: 1, leaf: 0, piece: 0 }], ObjectEdit { place: None, hidden: true });
        assert_eq!(
            e.pieces[&1],
            Piece::Added(Added {
                thing: Thing::Model { pack: 909, object: 4 },
                place: Place { at: [1.0, 2.0, 3.0], turn: [0.0; 3], size: [2.0; 3] },
                hidden: false,
                walks: None,
                emerge: None, own: false, stay: None, fight: Default::default(), sale: None,
                solid: Collide::Own
            })
        );
        assert!(matches!(&e.pieces[&2], Piece::Added(a) if a.hidden && a.thing == Thing::Character { region: 910, ordinal: 3 }));
        assert!(matches!(&e.pieces[&3], Piece::Solid(s) if s.shape == Shape::Ramp && s.place.size == [4.0, 2.0, 6.0] && !s.invisible));
        assert!(matches!(&e.pieces[&6], Piece::Solid(s) if s.shape == Shape::Box && s.invisible));
        let Piece::Event(ev) = &e.pieces[&4] else { panic!() };
        assert_eq!(ev.once, Once::Visit);
        assert_eq!(ev.trigger, Trigger::Area);
        assert_eq!(ev.tests, vec![Test::Flag { flag: 300, on: false }]);
        assert_eq!(
            ev.actions,
            vec![Action::Show(2), Action::Flag { flag: 300, on: true }, Action::Text("Look out!\nRun.".into())]
        );
        assert_eq!(e.pieces[&5], Piece::Added(Added { emerge: None, own: false, stay: None, fight: Default::default(), sale: None, thing: Thing::Item { id: 98 }, place: Place { at: [1.0, 0.0, 1.0], ..Place::default() }, hidden: false, walks: None, solid: Collide::Own }));
        assert_eq!(e.pieces[&7], Piece::Save(SavePoint { place: Place { at: [3.0, 0.0, 3.0], ..Place::default() } }));
        assert_eq!(
            e.pieces[&8],
            Piece::Door(Door { place: Place { at: [0.0, 0.0, 12.0], turn: [90.0, 0.0, 0.0], size: [3.0, 4.0, 1.0] }, to: Action::Go { pack: 91001, point: 2 }, exit: true, touch: false })
        );
        assert!(matches!(&e.pieces[&11], Piece::Door(d) if d.to == Action::Warp { pack: 951, entry: 0 } && !d.exit));
        assert_eq!(
            e.pieces[&9],
            Piece::Chest(Chest { pack: 951, group: 0, place: Place { at: [-4.0, 0.0, 6.0], turn: [45.0, 0.0, 0.0], size: [1.0; 3] }, reward: Reward::Item { id: 55, count: 2 }, key: 0, shot: ChestShot::Own })
        );
        assert!(matches!(&e.pieces[&10], Piece::Chest(c) if c.reward == Reward::Money(50) && c.pack == 947 && c.group == 3));
        assert_eq!(
            e.pieces[&12],
            Piece::Breakable(Breakable { pack: 909, index: 3, place: Place { at: [6.0, 0.0, -6.0], turn: [30.0, 0.0, 0.0], size: [1.0; 3] }, reward: Reward::Money(20), once: true, after: None, element: None })
        );
        assert_eq!(e.pieces[&13], Piece::Hill(Hill { place: Place { at: [20.0, 0.0, 20.0], turn: [45.0, 0.0, 0.0], size: [30.0, 6.0, 20.0] }, shape: 1 }));
        assert!(matches!(&e.pieces[&14], Piece::Water(w) if w.deep && w.back == Some(0) && w.place.at[1] == -1.0));
        assert!(matches!(&e.pieces[&15], Piece::Water(w) if !w.deep && w.back.is_none()));
        assert_eq!(e.pieces[&16], Piece::Camera(Camera { place: Place { at: [0.0, 5.0, -10.0], turn: [0.0, 20.0, 0.0], size: [1.0; 3] }, fov: CAMERA_FOV }));
        assert!(matches!(&e.pieces[&17], Piece::Camera(k) if k.fov == 35.0));
        let Piece::Event(scene) = &e.pieces[&18] else { panic!() };
        assert_eq!(
            scene.actions,
            vec![
                Action::Camera { id: 16, look: false, at: None },
                Action::Line { pack: 909, n: 4 },
                Action::Glide { id: 17, seconds: 2.5 },
                Action::Camera { id: 16, look: true, at: None },
                Action::CameraOff,
                Action::Movie(4)
            ]
        );
        assert_eq!(e.next_id(), 19);
        // A movie past the table, a glide too short and a field of view too wide are refused.
        assert!(!Edits::parse("neo-rs level 1\nevent 1 enter do movie 92\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nevent 1 enter do glide 2 0\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\ncamera 1 fov 170 at 0 0 0\n").1.is_empty());
        // The game's normal view is about 50 degrees high (focal length 512).
        assert!((Camera { place: Place::default(), fov: 50.2 }.focal() - 512.0).abs() < 1.0);
    }

    #[test]
    fn hills_rise_and_add_up() {
        let hill = |shape: u32, at: [f32; 3], size: [f32; 3]| Hill { place: Place { at, turn: [0.0; 3], size }, shape };
        let round = hill(0, [0.0; 3], [10.0, 4.0, 10.0]);
        // The top in the middle, nothing at and past the edge, smooth on the way.
        assert!((round.lift(0.0, 0.0) - 4.0).abs() < 1e-5);
        assert!((round.lift(2.5, 0.0) - 2.0).abs() < 1e-4);
        assert_eq!(round.lift(5.0, 0.0), 0.0);
        assert_eq!(round.lift(9.0, 9.0), 0.0);
        // A flat top over its inner half.
        let flat = hill(1, [0.0; 3], [10.0, 3.0, 10.0]);
        assert_eq!(flat.lift(2.4, 0.0), 3.0);
        assert!(flat.lift(4.0, 0.0) < 3.0);
        // A dip and a pit go down.
        assert!((hill(2, [0.0; 3], [10.0, 2.0, 10.0]).lift(0.0, 0.0) + 2.0).abs() < 1e-5);
        assert_eq!(hill(3, [0.0; 3], [10.0, 2.0, 10.0]).lift(1.0, 1.0), -2.0);
        // Its place's height is not used, and hills add up.
        let high = hill(0, [0.0, 50.0, 0.0], [10.0, 4.0, 10.0]);
        assert!((land_height(&[round, high], 0.0, 0.0) - 8.0).abs() < 1e-5);
        // Level at the top, leaning away from the middle on the side.
        assert!(land_normal(&[round], 0.0, 0.0)[1] > 0.999);
        assert!(land_normal(&[round], 2.5, 0.0)[0] > 0.3);
        // A long hill turned 90 degrees lies along z.
        let long = Hill { place: Place { at: [0.0; 3], turn: [90.0, 0.0, 0.0], size: [20.0, 1.0, 2.0] }, shape: 0 };
        assert!(long.lift(0.0, 8.0) > 0.0);
        assert_eq!(long.lift(8.0, 0.0), 0.0);
        let [x0, z0, x1, z1] = long.bounds();
        assert!((x0 + 1.0).abs() < 1e-4 && (x1 - 1.0).abs() < 1e-4 && (z0 + 10.0).abs() < 1e-4 && (z1 - 10.0).abs() < 1e-4);
        // Water covers its turned rectangle.
        let w = Water { look: None, place: Place { at: [0.0; 3], turn: [90.0, 0.0, 0.0], size: [20.0, 1.0, 2.0] }, deep: true, back: None, flow: None };
        assert!(w.covers(0.5, 9.0) && !w.covers(9.0, 0.5));
    }

    #[test]
    fn writes_what_it_reads() {
        let (e, _) = Edits::parse(SAMPLE);
        let text = e.write();
        let (again, errors) = Edits::parse(&text);
        assert_eq!(errors, vec![]);
        assert_eq!(again, e);
        assert_eq!(again.write(), text);
        assert!(text.starts_with("neo-rs level 1\n"));
        assert!(text.contains("object 13 hide\n"));
        assert!(text.contains("solid 3 ramp at 0 0 8 turn 90 0 0 size 4 2 6\n"));
    }

    #[test]
    fn a_mesh_splits_into_its_connected_pieces() {
        // Two quads that share no corner, the second drawn with its own copy of a corner (a
        // texture seam), and a triangle touching the first quad's corner.
        let positions = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
            [5.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [6.0, 0.0, 1.0],
            [5.0, 0.0, 1.0],
            [6.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [2.0, 1.0, 2.0],
            [2.0, 0.0, 2.0],
        ];
        let indices = [4, 5, 6, 0, 1, 2, 0, 2, 3, 8, 7, 4, 9, 10, 11];
        let (each, count) = pieces(&positions, &indices);
        assert_eq!(count, 2);
        assert_eq!(each, vec![0, 1, 1, 0, 1]);
        assert_eq!(pieces(&[], &[]), (vec![], 0));
    }

    #[test]
    fn bad_lines_are_skipped_with_their_numbers() {
        let text = "neo-rs level 1\nobject x hide\nadd 1 model 909 4\nsolid 1 box\nevent 2 ramp\nwobble\nadd 3 item 5 size 0 1 1\nevent 4 box do warp 1\n";
        let (e, errors) = Edits::parse(text);
        let lines: Vec<usize> = errors.iter().map(|e| e.line).collect();
        assert_eq!(lines, vec![2, 4, 5, 6, 7, 8]);
        assert_eq!(e.pieces.len(), 1);
        assert!(errors[1].message.contains("twice"));
    }

    #[test]
    fn a_missing_header_is_reported_but_the_lines_kept() {
        let (e, errors) = Edits::parse("object 3 hide\n");
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].line, 1);
        assert!(e.objects[&3].hidden);
        let (_, errors) = Edits::parse("neo-rs level 9\nobject 3 hide\n");
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn empty_edits_write_just_the_header() {
        let e = Edits::default();
        assert!(e.is_empty());
        assert_eq!(e.write(), "neo-rs level 1\n");
        assert_eq!(e.next_id(), 1);
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn a_place_goes_to_a_matrix_and_back() {
        for p in [
            Place::default(),
            Place { at: [1.0, 2.0, 3.0], turn: [90.0, 0.0, 0.0], size: [2.0, 2.0, 2.0] },
            Place { at: [-4.0, 0.5, 9.0], turn: [-135.0, 20.0, 10.0], size: [1.0, 3.0, 0.5] },
        ] {
            let back = Place::from_matrix(&p.matrix());
            for k in 0..3 {
                assert!(near(back.at[k], p.at[k]) && near(back.turn[k], p.turn[k]) && near(back.size[k], p.size[k]), "{p:?} came back as {back:?}");
            }
        }
        // Yaw 90 turns the front (+Z) to +X.
        let p = Place { turn: [90.0, 0.0, 0.0], ..Place::default() };
        let f = p.point([0.0, 0.0, 1.0]);
        assert!(near(f[0], 1.0) && near(f[2], 0.0));
        let l = p.local(f);
        assert!(near(l[2], 1.0));
    }

    #[test]
    fn a_box_is_one_push_box_with_its_top_as_floor() {
        let s = Solid { shape: Shape::Box, place: Place { at: [10.0, 1.0, 0.0], turn: [0.0; 3], size: [4.0, 2.0, 6.0] }, invisible: false };
        let b = s.boxes();
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].origin, [8.0, 1.0, -3.0]);
        assert_eq!(b[0].extents, [2.0, 4.0, 6.0]);
        assert_eq!(s.top(10.0, 2.9, 100.0).map(|t| t.0), Some(3.0));
        assert_eq!(s.top(12.5, 0.0, 100.0), None);
        // Under the top: not found from below it.
        assert_eq!(s.top(10.0, 0.0, 2.0), None);
        // The hero is pushed out of its side.
        assert!(crate::contact::push([7.5, 1.5, 0.0], &b[0], 1.0).is_some());
    }

    #[test]
    fn a_ramp_climbs_from_front_to_back() {
        let s = Solid { shape: Shape::Ramp, place: Place { at: [0.0; 3], turn: [0.0; 3], size: [4.0, 2.0, 8.0] }, invisible: false };
        let h = |z: f32| s.top(0.0, z, 100.0).unwrap().0;
        assert!(near(h(-4.0), 0.0));
        assert!(near(h(0.0), 1.0));
        assert!(near(h(3.9), 1.975));
        let (_, n) = s.top(0.0, 0.0, 100.0).unwrap();
        assert!(n[1] > 0.9, "a 14 degree ramp is walkable");
        // Turned to face +X, it climbs along X.
        let t = Solid { place: Place { turn: [90.0, 0.0, 0.0], ..s.place }, ..s };
        assert!(near(t.top(2.0, 0.0, 100.0).unwrap().0, 1.5));
        // Nothing beside it.
        assert_eq!(s.top(3.0, 0.0, 100.0), None);
    }

    #[test]
    fn event_areas_hold_points() {
        let e = Event { trigger: Trigger::Area, shape: Shape::Box, place: Place { at: [5.0, 0.0, 5.0], turn: [45.0, 0.0, 0.0], size: [2.0, 3.0, 2.0] }, once: Once::Always, tests: vec![], actions: vec![] };
        assert!(e.contains([5.0, 1.0, 5.0]));
        assert!(e.contains([5.0, 1.0, 6.3]), "the turned square reaches its corner");
        assert!(!e.contains([5.0, 3.5, 5.0]));
        let c = Event { shape: Shape::Cylinder, ..e.clone() };
        assert!(!c.contains([5.0, 1.0, 6.3]));
        assert!(c.contains([5.0, 1.0, 5.9]));
    }

    fn walk_in(id_once: bool, needs: Option<(u32, bool)>) -> Event {
        Event {
            trigger: Trigger::Area,
            shape: Shape::Box,
            place: Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [4.0, 3.0, 4.0] },
            once: if id_once { Once::Visit } else { Once::Always },
            tests: needs.map(|(flag, on)| Test::Flag { flag, on }).into_iter().collect(),
            actions: vec![Action::Text("hi".into())],
        }
    }

    /// The tests of an event, with story flags from `flag` (as play checks them, less items, values and money).
    fn flag_ok(flag: impl Fn(u32) -> bool) -> impl Fn(u32, &Event) -> bool {
        move |_, e: &Event| e.tests.iter().all(|t| match t {
            Test::Flag { flag: f, on } => flag(*f) == *on,
            _ => true,
        })
    }

    #[test]
    fn an_event_runs_when_the_hero_walks_in_and_again_after_he_leaves() {
        let e = walk_in(false, None);
        let mut run = EventRun::default();
        let flags = |_: u32| false;
        assert_eq!(run.step([(7, &e)], [10.0, 0.0, 0.0], &[], flag_ok(flags)), Vec::<u32>::new());
        assert_eq!(run.step([(7, &e)], [0.0, -0.1, 0.0], &[], flag_ok(flags)), vec![7], "feet a little under the floor count");
        assert_eq!(run.step([(7, &e)], [0.5, 0.0, 0.0], &[], flag_ok(flags)), Vec::<u32>::new(), "not again while he stays");
        run.step([(7, &e)], [10.0, 0.0, 0.0], &[], flag_ok(flags));
        assert_eq!(run.step([(7, &e)], [0.0, 0.0, 0.0], &[], flag_ok(flags)), vec![7], "again after leaving");
        assert!(run.has_run(7));
        // Once a visit: not after leaving and coming back.
        let once = walk_in(true, None);
        let mut run = EventRun::default();
        run.step([(1, &once)], [10.0, 0.0, 0.0], &[], flag_ok(flags));
        assert_eq!(run.step([(1, &once)], [0.0, 0.0, 0.0], &[], flag_ok(flags)), vec![1]);
        run.step([(1, &once)], [10.0, 0.0, 0.0], &[], flag_ok(flags));
        assert_eq!(run.step([(1, &once)], [0.0, 0.0, 0.0], &[], flag_ok(flags)), Vec::<u32>::new());
    }

    #[test]
    fn an_event_waits_for_its_flag_and_not_on_arrival() {
        let e = walk_in(false, Some((300, true)));
        let mut run = EventRun::default();
        run.step([(2, &e)], [10.0, 0.0, 0.0], &[], flag_ok(|_| false));
        assert_eq!(run.step([(2, &e)], [0.0, 0.0, 0.0], &[], flag_ok(|_| false)), Vec::<u32>::new(), "flag 300 is off");
        assert_eq!(run.step([(2, &e)], [0.0, 0.0, 0.0], &[], flag_ok(|f| f == 300)), vec![2], "runs once it is set, still inside");
        // Standing in an area as the world starts is an arrival, not a walk in.
        let plain = walk_in(false, None);
        let mut run = EventRun::default();
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], &[], flag_ok(|_| false)), Vec::<u32>::new());
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], &[], flag_ok(|_| false)), Vec::<u32>::new());
        run.step([(3, &plain)], [10.0, 0.0, 0.0], &[], flag_ok(|_| false));
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], &[], flag_ok(|_| false)), vec![3]);
        // Put into it by a warp in the same world: an arrival too.
        run.step([(3, &plain)], [10.0, 0.0, 0.0], &[], flag_ok(|_| false));
        run.arrived([(3, &plain)], [0.0, 0.0, 0.0]);
        assert_eq!(run.step([(3, &plain)], [0.0, 0.0, 0.0], &[], flag_ok(|_| false)), Vec::<u32>::new());
    }

    #[test]
    fn characters_are_pushed_out_of_solids_sideways_only() {
        let wall = Solid { shape: Shape::Box, place: Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [4.0, 2.0, 1.0] }, invisible: false };
        let boxes = wall.boxes();
        // Feet just inside its front face, near the middle: out through the front (-z), r beyond it.
        let mut p = [0.3, 0.0, -0.3];
        assert!(push_out_sideways(&mut p, &boxes, 1.0, 3.5));
        assert!((p[2] - -1.5).abs() < 1e-4 && (p[0] - 0.3).abs() < 1e-4 && p[1] == 0.0, "{p:?}");
        // Standing on its top, or walking under a raised one: left alone.
        let mut on_top = [0.0, 2.0, 0.0];
        assert!(!push_out_sideways(&mut on_top, &boxes, 1.0, 3.5));
        let raised = Solid { place: Place { at: [0.0, 5.0, 0.0], ..wall.place }, ..wall };
        let mut under = [0.0, 0.0, 0.0];
        assert!(!push_out_sideways(&mut under, &raised.boxes(), 1.0, 3.5));
        // Turned 90 degrees, its long side faces x: pushed out along x.
        let turned = Solid { place: Place { turn: [90.0, 0.0, 0.0], ..wall.place }, ..wall };
        let mut q = [0.2, 0.0, 0.5];
        assert!(push_out_sideways(&mut q, &turned.boxes(), 1.0, 3.5));
        assert!((q[0].abs() - 1.5).abs() < 1e-3 && (q[2] - 0.5).abs() < 1e-3, "{q:?}");
    }

    #[test]
    fn quotes_keep_semicolons_and_backslashes() {
        let (e, errors) = Edits::parse("neo-rs level 1\nevent 1 cylinder size 3 2 3 do text \"a; b \\\\ c\"\n");
        assert_eq!(errors, vec![]);
        let Piece::Event(ev) = &e.pieces[&1] else { panic!() };
        assert_eq!(ev.actions, vec![Action::Text("a; b \\ c".into())]);
        assert!(e.write().contains("text \"a; b \\\\ c\""));
    }
    const QUESTS: &str = "neo-rs level 1
add 2 character 914 1 at 4 0 6
add 5 item 135 at 0 0 10
point 9 at 0 0 -20 turn 180 0 0
event 6 talk 2 at 4 0 6 if quest \"Apples\" new do say \"Lucy\" \"Bring me 3 apples.\"; quest \"Apples\" \"Find 3 apples ({apples}/3)\"
event 7 pickup 5 once ever do add apples 1; wait 0.5
event 8 when if value apples >= 3 and quest \"Apples\" active and item 12 < 1 and money != 7 do done \"Apples\"; give 12 1; take 4 2; money -50; heal; set apples 0; save
event 10 defeat 2 do text \"Gone.\"; go 91000 9; warp 909 0; show 5; hide 5; flag 742 off
event 11 enter once do flag 742 on
";

    #[test]
    fn reads_and_writes_quest_events() {
        let (e, errors) = Edits::parse(QUESTS);
        assert_eq!(errors, vec![]);
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(ev) => ev.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!(ev(6).trigger, Trigger::Talk(2));
        assert_eq!(ev(6).place.at, [4.0, 0.0, 6.0]);
        assert_eq!(ev(6).tests, vec![Test::Quest { name: "Apples".into(), is: QuestIs::New }]);
        assert_eq!(ev(6).actions[0], Action::Say { who: "Lucy".into(), text: "Bring me 3 apples.".into() });
        assert_eq!(ev(7).trigger, Trigger::Pickup(5));
        assert_eq!(ev(7).once, Once::Ever);
        assert_eq!(ev(7).actions, vec![Action::Add { name: "apples".into(), n: 1 }, Action::Wait(0.5)]);
        assert_eq!(ev(8).trigger, Trigger::When);
        assert_eq!(
            ev(8).tests,
            vec![
                Test::Value { name: "apples".into(), op: Op::Ge, n: 3 },
                Test::Quest { name: "Apples".into(), is: QuestIs::Active },
                Test::Item { id: 12, op: Op::Lt, n: 1 },
                Test::Money { op: Op::Ne, n: 7 },
            ]
        );
        assert_eq!(ev(8).actions[1..4], [Action::Give { item: 12, n: 1 }, Action::Take { item: 4, n: 2 }, Action::Money(-50)]);
        assert_eq!(ev(8).actions.last(), Some(&Action::Save));
        assert_eq!(ev(10).trigger, Trigger::Defeat(2));
        assert_eq!(ev(10).actions[1], Action::Go { pack: 91000, point: 9 });
        assert_eq!(ev(11).trigger, Trigger::Enter);
        assert_eq!(ev(11).once, Once::Visit);
        assert_eq!(e.pieces[&9], Piece::Point(Point { place: Place { at: [0.0, 0.0, -20.0], turn: [180.0, 0.0, 0.0], size: [1.0; 3] }, sound: None }));
        let text = e.write();
        let (again, errors) = Edits::parse(&text);
        assert_eq!(errors, vec![]);
        assert_eq!(again, e);
        assert!(text.contains("event 6 talk 2 at 4 0 6 if quest \"Apples\" new do say \"Lucy\""), "{text}");
        assert!(text.contains("event 7 pickup 5 once ever do add apples 1; wait 0.5\n"), "{text}");
        assert!(text.contains("point 9 at 0 0 -20 turn 180 0 0\n"), "{text}");
        // Bad tests and actions are reported.
        let (_, errors) = Edits::parse("neo-rs level 1\nevent 1 when if value 9lives > 1 do heal\nevent 2 when if money ~ 3\nevent 3 enter do jump\nevent 4 talk do heal\n");
        assert_eq!(errors.len(), 4, "{errors:?}");
    }

    #[test]
    fn a_new_world_reads_back() {
        let e = Edits { level: Some(NewLevel { name: "Snow Hill".into(), ground: 3, sky: 2, ..NewLevel::default() }), start: Some(Place::default()), ..Edits::default() };
        let text = e.write();
        assert!(text.contains("name \"Snow Hill\"\nground snow\nsky 2\nstart\n"), "{text}");
        let (again, errors) = Edits::parse(&text);
        assert_eq!(errors, vec![]);
        assert_eq!(again, e);
        // Out-of-range settings are reported.
        let (_, errors) = Edits::parse("neo-rs level 1\nground lava\nsky 0\n");
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    #[test]
    fn talk_pickup_defeat_enter_and_when_events_run_when_they_should() {
        let (e, _) = Edits::parse(QUESTS);
        let events: Vec<(u32, Event)> = e.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(ev) = p { Some((id, ev.clone())) } else { None }).collect();
        let all = || events.iter().map(|(id, e)| (*id, e));
        let mut progress = Progress::default();
        let mut run = EventRun::default();
        let far = [100.0, 0.0, 100.0];
        // Tests as play checks them: quest values and quests from the progress, no items, 10 Neopoints.
        let check = |p: &Progress| {
            let p = p.clone();
            move |id: u32, e: &Event| {
                !(e.once == Once::Ever && p.ran.contains(&(91000, id)))
                    && e.tests.iter().all(|t| match t {
                        Test::Value { name, op, n } => op.holds(p.value(name), *n),
                        Test::Quest { name, is } => p.quest(name) == *is,
                        Test::Step { name, op, n } => op.holds(p.step(name) as i32, *n),
                        Test::Item { op, n, .. } => op.holds(0, *n),
                        Test::Money { op, n } => op.holds(10, *n),
                        Test::Flag { .. } => true,
                        Test::Alive { op, n, .. } | Test::Hp { op, n, .. } => op.holds(0, *n),
                        Test::HeroHp { .. } | Test::Near { .. } | Test::Hero(_) | Test::Chance(_) | Test::Time { .. } | Test::Movie { .. } | Test::Clock { .. } | Test::Score { .. } | Test::Mote { .. } | Test::Dig { .. } | Test::Petpet(_) | Test::Players { .. } | Test::Best { .. } | Test::Spawned { .. } | Test::Hits { .. } => true,
                        Test::Switch { .. } | Test::Gate { .. } | Test::Facing { .. } => true,
                    })
            }
        };
        assert_eq!(run.step(all(), far, &[], check(&progress)), vec![11], "the enter event, on the first step");
        assert_eq!(run.step(all(), far, &[], check(&progress)), Vec::<u32>::new());
        assert_eq!(run.step(all(), far, &[Happening::Talk(2)], check(&progress)), vec![6]);
        progress.set_quest("Apples", "Find 3 apples ({apples}/3)");
        assert_eq!(run.step(all(), far, &[Happening::Talk(2)], check(&progress)), Vec::<u32>::new(), "the quest isn't new now");
        assert_eq!(run.step(all(), far, &[Happening::Pickup(5)], check(&progress)), vec![7]);
        progress.ran.insert((91000, 7));
        progress.values.insert("apples".into(), 3);
        assert_eq!(run.step(all(), far, &[Happening::Pickup(5)], check(&progress)), vec![8], "once ever: 7 doesn't run again; 8's tests came true");
        assert_eq!(run.step(all(), far, &[], check(&progress)), Vec::<u32>::new(), "a when event runs as they come true, not while they hold");
        progress.values.insert("apples".into(), 0);
        run.step(all(), far, &[], check(&progress));
        progress.values.insert("apples".into(), 4);
        assert_eq!(run.step(all(), far, &[], check(&progress)), vec![8], "again after they stopped holding");
        assert_eq!(run.step(all(), far, &[Happening::Defeat(2), Happening::Talk(9)], check(&progress)), vec![10]);
        // A new visit: the enter event again.
        let mut run = EventRun::default();
        assert_eq!(run.step(all(), far, &[], check(&progress)), vec![8, 11]);
    }

    #[test]
    fn progress_keeps_quests_values_and_events_by_slot() {
        let mut p = Progress::default();
        assert_eq!(p.quest("Apples"), QuestIs::New);
        assert!(p.set_quest("Apples", "Find {apples} \"apples\""));
        assert!(!p.set_quest("Apples", "Bring them back"));
        assert_eq!(p.quest("Apples"), QuestIs::Active);
        assert!(p.finish("Apples"));
        assert!(!p.finish("Apples"));
        assert_eq!(p.quest("Apples"), QuestIs::Done);
        p.values.insert("apples".into(), -3);
        p.ran.insert((91000, 7));
        p.world = Some((91001, [1.5, 0.0, -2.0], 90.0));
        let slots = vec![(0, Progress::default()), (u64::MAX, p.clone())];
        let text = Progress::write_slots(&slots);
        assert!(text.starts_with("neo-rs progress 1\nslot 18446744073709551615\n"), "empty games aren't written: {text}");
        let (back, errors) = Progress::parse_slots(&text);
        assert_eq!(errors, vec![]);
        assert_eq!(back, vec![(u64::MAX, p)]);
        let (_, errors) = Progress::parse_slots("neo-rs progress 1\nvalue a 1\nslot 1\nquest \"x\" maybe \"\"\n");
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn values_fill_texts_and_comparisons_hold() {
        let v = |n: &str| if n == "apples" { 2 } else { 0 };
        assert_eq!(fill("Apples: {apples}/3, {pears}, {not a name}, {", v), "Apples: 2/3, 0, {not a name}, {");
        assert!(Op::Ge.holds(3, 3) && !Op::Gt.holds(3, 3) && Op::Ne.holds(1, 2) && Op::Le.holds(-1, 0));
        assert_eq!(Op::from_word("=="), Some(Op::Eq));
        assert!(value_name_ok("_a1") && !value_name_ok("1a") && !value_name_ok("") && !value_name_ok("a-b"));
    }

    #[test]
    fn cuts_and_characters_that_come_up_read_back() {
        let text = "neo-rs level 1
add 2 character 910 3 at 0 0 5 emerge 8
cut 3 back 0 at 1 0 2 turn 90 0 0 size 4 3 6
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        assert!(matches!(&e.pieces[&2], Piece::Added(a) if a.emerge == Some(8.0) && a.walks.is_none()));
        let Piece::Cut(k) = e.pieces[&3] else { panic!() };
        assert_eq!(k.back, Some(0));
        assert!(k.over(3.5, 2.0) && !k.over(1.0, 4.5));
        // Turned a quarter: its 4 wide runs along z, its 6 deep along x.
        assert!(k.contains([3.5, 1.0, 2.0]) && k.contains([1.0, 2.9, 3.9]));
        assert!(!k.contains([1.0, 3.1, 2.0]) && !k.contains([1.0, 1.0, 4.5]) && !k.contains([1.0, -0.1, 2.0]));
        let again = e.write();
        assert!(again.contains("add 2 character 910 3 at 0 0 5 emerge 8\n"), "{again}");
        assert!(again.contains("cut 3 back 0 at 1 0 2 turn 90 0 0 size 4 3 6\n"), "{again}");
        let (_, errors) = Edits::parse("neo-rs level 1\npath 4 dirt width 2 points 0 0 0 5 0 0\nadd 2 character 910 3 walks 4 emerge 8\n");
        assert!(errors.iter().any(|x| x.message.contains("doesn't walk a path")), "{errors:?}");
        let (_, errors) = Edits::parse("neo-rs level 1\nadd 2 item 5 emerge 8\n");
        assert!(errors.iter().any(|x| x.message.contains("only a character")), "{errors:?}");
        assert!(check(text, 91000, true).1.iter().any(|p| p.message.contains("cut 3 is in your own world")));
    }

    #[test]
    fn paths_names_walks_and_music_read_back() {
        let text = "neo-rs level 1
name \"Path test\"
ground grass
sky 1
music 1207
add 2 character 914 0 at 2 0 5 walks 3
name 2 \"Lucy\"
path 3 cobbles width 2.5 loop at 0 0 10 turn 90 0 0 points 0 0 0 6 0 2 12 0 0
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        assert_eq!(e.level.as_ref().and_then(|l| l.music), Some(1207));
        assert_eq!(e.name(2), Some("Lucy"));
        assert!(matches!(&e.pieces[&2], Piece::Added(a) if a.walks == Some(3)));
        let Piece::Path(p) = &e.pieces[&3] else { panic!() };
        assert_eq!((p.look, p.width, p.closed, p.points.len()), (4, 2.5, true, 3));
        assert_eq!(p.place.turn, [90.0, 0.0, 0.0]);
        assert_eq!(Edits::parse(&e.write()), (e.clone(), vec![]));
        // A name before its piece, a path of one point, a model that walks and an unknown look are errors.
        let bad = "neo-rs level 1
name 4 \"x\"
path 5 dirt width 2 points 0 0 0
add 6 model 909 1 walks 5
path 7 lava width 2 points 0 0 0 1 0 1
path 8 dirt width 99 points 0 0 0 1 0 1
";
        assert_eq!(Edits::parse(bad).1.len(), 5);
    }

    #[test]
    fn a_path_curves_through_its_points_in_its_place() {
        // Turned 90 degrees: local +X runs along world -Z; sized 2, so its points are twice as far.
        let p = Path { place: Place { at: [10.0, 0.0, 0.0], turn: [90.0, 0.0, 0.0], size: [2.0; 3] }, points: vec![[0.0; 3], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]], look: 0, width: 2.0, closed: false };
        let w = p.world_points();
        assert!((w[2][0] - 10.0).abs() < 1e-4 && (w[2][2] + 20.0).abs() < 1e-4, "{w:?}");
        let back = p.local_point(w[1]);
        assert!(back.iter().zip([5.0, 0.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-4), "{back:?}");
        // The curve passes through every point, and its samples are about the step apart.
        let c = p.curve(1.0);
        assert_eq!(c.first().copied(), Some(w[0]));
        assert_eq!(c.last().copied(), Some(w[2]));
        assert!(c.iter().any(|q| (q[2] - w[1][2]).abs() < 1e-4));
        assert!(c.windows(2).all(|s| length(sub(s[1], s[0])) <= 1.01));
        let (d, _) = p.distance(11.0, -10.0).unwrap();
        assert!((d - 1.0).abs() < 1e-3, "{d}");
        // A closed path comes back to its start.
        let ring = Path { closed: true, ..p.clone() };
        let r = ring.curve(1.0);
        assert_eq!(r.first(), r.last());
        assert!(r.len() > c.len());
    }

    #[test]
    fn cylinders_and_steps_read_back_and_are_met() {
        let text = "neo-rs level 1
solid 1 cylinder at 0 0 0 size 4 3 4
solid 2 steps at 10 0 0 turn 90 0 0 size 4 2 6
solid 3 cylinder at 0 0 20 turn 0 90 0 size 2 8 2
solid 4 cylinder at 0 0 -20 size 12 2 4
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let again = e.write();
        assert!(again.contains("solid 1 cylinder size 4 3 4\n"), "{again}");
        assert!(again.contains("solid 2 steps at 10 0 0 turn 90 0 0 size 4 2 6\n"), "{again}");
        assert_eq!(piece_word(&e.pieces[&2]), "steps");
        let Piece::Solid(c) = e.pieces[&1] else { panic!() };
        // Its top is its round end, and nothing beyond it.
        assert_eq!(c.top(0.0, 1.9, 100.0).map(|t| t.0), Some(3.0));
        assert_eq!(c.top(1.45, 1.45, 100.0), None);
        // A body is pushed out all round it, to about its radius and the body's.
        let boxes = c.boxes();
        assert_eq!(boxes.len(), CYLINDER_SIDES);
        for k in 0..36 {
            let t = (k as f32 * 10.0).to_radians();
            let mut p = [2.5 * t.cos(), 0.5, 2.5 * t.sin()];
            assert!(crate::contact::resolve(&mut p, &boxes, 1.0), "{k}");
            let r = p[0].hypot(p[2]);
            assert!(r > 2.9 && r < 3.3, "{k}: {r}");
        }
        // Lying on its side (pitched a quarter): a log whose round side is walked along, its middle at the floor.
        let Piece::Solid(log) = e.pieces[&3] else { panic!() };
        let t = log.top(0.0, 24.0, 100.0).map(|t| t.0).unwrap();
        assert!(t > 0.95 && t < 1.01, "{t}");
        // A long oval: its top is all of the oval, and nothing reaches out of it.
        let Piece::Solid(oval) = e.pieces[&4] else { panic!() };
        assert!(oval.top(5.5, -20.0, 100.0).is_some() && oval.top(0.0, -18.1, 100.0).is_some() && oval.top(5.5, -19.0, 100.0).is_none());
        for b in oval.boxes() {
            for k in 0..8 {
                let q = (0..3).fold(b.origin, |q, i| if k & (1 << i) != 0 { add(q, mul(b.axes[i], b.extents[i])) } else { q });
                assert!((q[0] / 6.0).powi(2) + ((q[2] + 20.0) / 2.0).powi(2) <= 1.0 + 1e-3, "{q:?}");
            }
        }
        // Steps are met as the ramp under them and drawn as 5 treads (2 high, 0.4 each), the ramp within half a step
        // of each tread over it.
        let Piece::Solid(s) = e.pieces[&2] else { panic!() };
        assert_eq!(s.boxes(), Solid { shape: Shape::Ramp, ..s }.boxes());
        let treads = stair_treads(2.0, 6.0);
        assert_eq!(treads.len(), 5);
        let ramp = |z: f32| (z + 3.0) / 6.0 * 2.0;
        for (z0, z1, top) in &treads {
            for z in [*z0, (z0 + z1) / 2.0, *z1] {
                assert!((ramp(z) - top).abs() <= 0.2 + 1e-4, "{z} {top}");
            }
        }
        assert!(near(treads[4].1, 3.0) && near(treads[4].2, 2.0) && near(treads[0].0, -2.4));
        // Too steep to walk up: the checker says so.
        let (_, problems) = check("neo-rs level 1\nsolid 1 steps size 4 3 4\n", 91000, true);
        assert!(problems.iter().any(|p| p.message.contains("steeper")), "{problems:?}");
        // An event area is still a box or a cylinder.
        assert!(!Edits::parse("neo-rs level 1\nevent 1 steps do heal\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nsolid 1 cone\n").1.is_empty());
    }

    #[test]
    fn rocks_stand_on_the_ground_and_are_met_as_solids() {
        let text = "neo-rs level 1
hill 1 round at 0 0 0 size 40 4 40
hill 2 cliff at 0 0 0 turn 90 0 0 size 10 6 8
hill 3 cave at 50 0 0 size 12 6 16
hill 4 tunnel at -50 0 0 size 12 6 16
hill 5 steps at 0 0 50 size 4 2 6
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        assert!(e.write().contains("hill 3 cave at 50 0 0 size 12 6 16\n"));
        let hills: Vec<Hill> = e.pieces.values().filter_map(|p| if let Piece::Hill(h) = p { Some(*h) } else { None }).collect();
        // Rock doesn't raise the ground; it stands on it: the cliff's top is 6 over the round hill's 4.
        assert!(near(land_height(&hills, 0.0, 0.0), 4.0));
        let boxes = rock_boxes(Land { hills: &hills, terrain: None });
        let top = |x: f32, z: f32| boxes.iter().filter_map(|b| box_top(b, x, z)).map(|t| t.0).fold(f32::MIN, f32::max);
        assert!(near(top(0.0, 0.0), 10.0));
        // Turned a quarter: its 10 wide runs along z, its 8 deep along x.
        assert!(near(top(0.0, 4.5), 10.0) && top(4.5, 0.0) == f32::MIN);
        // Its sides reach under the slope of the hill it stands on.
        let cliff = hills[1];
        assert!(cliff.rock_foot(Land { hills: &hills, terrain: None }) < -0.5);
        // The cave: walked into on the ground under its roof, closed at its end; the tunnel open right through.
        let free = |p: [f32; 3]| {
            let mut q = p;
            !crate::contact::resolve(&mut q, &boxes, 1.0)
        };
        assert!(free([50.0, 0.5, -9.5]) && free([50.0, 0.5, 0.0]) && !free([50.0, 0.5, 3.0]) && !free([47.0, 0.5, 0.0]));
        assert!(free([-50.0, 0.5, 0.0]) && free([-50.0, 0.5, 7.5]));
        assert!(near(top(50.0, 0.0), 6.0));
        // Steps: met as a ramp from the ground up to 2.
        assert!(near(top(0.0, 47.0), 0.0) && near(top(0.0, 50.0), 1.0));
        // A cave too low for the hero is warned of, and rock in a world of the disc as any hill.
        let (_, problems) = check("neo-rs level 1\nhill 1 cave size 12 4 16\n", 91000, true);
        assert!(problems.iter().any(|p| p.message.contains("opening")), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nhill 1 cliff size 12 4 16\n", 1077, false);
        assert!(problems.iter().any(|p| p.message.contains("world of the disc")), "{problems:?}");
    }

    #[test]
    fn terrain_adds_to_the_hills_carries_rocks_and_holds_steps_up_steep_ground() {
        use crate::terrain::Brush;
        let (mut e, errors) = Edits::parse("neo-rs level 1\nname \"Vale\"\nterrain 2\nhill 1 round at 0 0 0 size 20 3 20\nhill 2 cliff at 30 0 0 size 6 4 6\n");
        assert_eq!(errors, vec![]);
        assert!(e.write().contains("sky 1\nterrain 2\n") && !e.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nterrain 3\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nterrain 2\nterrain 4\n").1.is_empty());
        assert!(!Edits { terrain: Some(Terrain::new(2.0)), ..Default::default() }.is_empty());
        let t = e.terrain.as_mut().unwrap();
        // A raised ring of ground: the hill's 3 and the terrain's 2 add up.
        for _ in 0..2 {
            t.sculpt(Brush::Raise, 0.0, 0.0, 40.0, 1.0, 0.0);
            t.sculpt(Brush::Raise, 30.0, 0.0, 10.0, 1.0, 0.0);
        }
        let hills: Vec<Hill> = e.pieces.values().filter_map(|p| if let Piece::Hill(h) = p { Some(*h) } else { None }).collect();
        let land = Land { hills: &hills, terrain: e.terrain.as_ref() };
        assert!(near(land.height(0.0, 0.0), 5.0) && !land.is_flat());
        assert!(Land { hills: &hills[1..], terrain: None }.is_flat());
        // The cliff stands on the terrain under it (its own raise and the wide one's edge).
        let rock = hills[1].rock_place(land);
        assert!(rock.at[1] > 2.0 && near(rock.at[1], land.height(30.0, 0.0)));
        assert!(rock_boxes(land).iter().any(|b| box_top(b, 30.0, 0.0).is_some_and(|t| near(t.0, rock.at[1] + 4.0))));
        // A wall of ground 10 high over 4 units: a step up it is turned along it; a step down it, along it, or
        // over it in the air isn't.
        let mut w = Terrain::new(1.0);
        for i in -20..=20 {
            for j in 0..=40 {
                w.set_point(i, j, (j as f32 - 20.0).clamp(0.0, 4.0) * 2.5);
            }
        }
        let wall = Land { hills: &[], terrain: Some(&w) };
        assert!(wall.normal(0.0, 22.0)[1] < LAND_STEEP && wall.normal(0.0, 10.0)[1] > 0.99);
        let mut up = [0.3, 0.0, 20.5];
        assert!(wall.hold([0.0, 0.0, 19.9], &mut up) && near(up[2], 19.9) && near(up[0], 0.3));
        let mut down = [0.0, 10.0, 21.0];
        assert!(!wall.hold([0.0, 10.0, 21.6], &mut down));
        let mut air = [0.0, 9.0, 21.0];
        assert!(!wall.hold([0.0, 9.0, 20.4], &mut air));
        let mut flat = [0.0, 0.0, 10.5];
        assert!(!wall.hold([0.0, 0.0, 10.0], &mut flat));
        // Terrain only in a flat world of the user's.
        let (_, problems) = check("neo-rs level 1\nterrain 2\n", 1077, false);
        assert!(problems.iter().any(|p| p.message.contains("terrain is in a world of the disc") && !p.error), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nname \"On\"\nbase 1077\nterrain 2\nstart at 0 0 0\n", 91000, true);
        assert!(problems.iter().any(|p| p.message.contains("own ground") && p.line == 4), "{problems:?}");
    }

    #[test]
    fn cuts_can_take_the_placed_objects_floors_and_the_levels_boxes() {
        let text = "neo-rs level 1\ncut 1 back 0 objects boxes at 0 0 0 size 4 3 4\ncut 2 boxes at 9 0 0 size 4 3 4\n";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let Piece::Cut(k) = e.pieces[&1] else { panic!() };
        assert!(k.objects && k.boxes && k.back == Some(0));
        let Piece::Cut(k) = e.pieces[&2] else { panic!() };
        assert!(!k.objects && k.boxes && k.back.is_none());
        let again = e.write();
        assert!(again.contains("cut 1 back 0 objects boxes size 4 3 4\n"), "{again}");
        assert!(again.contains("cut 2 boxes at 9 0 0 size 4 3 4\n"), "{again}");
        assert!(Edits::parse("neo-rs level 1\ncut 1 boxes objects size 4 3 4\n").1.is_empty());
    }

    #[test]
    fn paint_reads_back_and_reaches_its_edge() {
        let text = "neo-rs level 1\npaint 1 sand at 5 0 5 turn 90 0 0 size 10 4 6\npaint 2 snow square size 4 4 4\n";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let again = e.write();
        assert!(again.contains("paint 1 sand at 5 0 5 turn 90 0 0 size 10 4 6\n"), "{again}");
        assert!(again.contains("paint 2 snow square size 4 4 4\n"), "{again}");
        let Piece::Paint(p) = e.pieces[&1] else { panic!() };
        assert_eq!(p.look, 2);
        assert!(near(p.reach(5.0, 5.0), 0.0));
        // Turned a quarter: its 10 wide runs along z.
        assert!(near(p.reach(5.0, 10.0), 1.0) && near(p.reach(8.0, 5.0), 1.0));
        let Piece::Paint(q) = e.pieces[&2] else { panic!() };
        assert!(near(q.reach(2.0, 2.0), 1.0) && near(q.reach(2.0, 0.0), 1.0));
        assert!(Edits::parse("neo-rs level 1\npaint 1 lava size 4 4 4\n").1.iter().any(|x| x.message.contains("isn't a ground")));
        assert_eq!(piece_word(&e.pieces[&1]), "paint");
    }

    #[test]
    fn paint_and_terrain_layers_take_disc_ground_textures() {
        let text = "neo-rs level 1\nname \"Vale\"\nterrain 2\nlayer 1 grass\nlayer 3 texture 1023 11 repeat 6\npaint 1 texture 1023 4 soft 0.5 at 5 0 5 size 10 4 6\npaint 2 snow square repeat 4 size 4 4 4\n";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let t = e.terrain.as_ref().unwrap();
        assert_eq!(t.layers[&1], Layer { look: 1, texture: None, repeat: crate::terrain::LOOK_REPEAT });
        assert_eq!(t.layers[&3], Layer { look: 0, texture: Some(GroundTexture { pack: 1023, group: 11 }), repeat: 6.0 });
        let Piece::Paint(p) = e.pieces[&1] else { panic!() };
        assert_eq!((p.texture, p.repeat, p.soft, p.square), (Some(GroundTexture { pack: 1023, group: 4 }), crate::terrain::TEXTURE_REPEAT, 0.5, false));
        let again = e.write();
        for line in ["terrain 2\nlayer 1 grass\nlayer 3 texture 1023 11 repeat 6\n", "paint 1 texture 1023 4 soft 0.5 at 5 0 5 size 10 4 6\n", "paint 2 snow square repeat 4 size 4 4 4\n"] {
            assert!(again.contains(line), "{line} in {again}");
        }
        assert_eq!(Edits::parse(&again).0, e);
        // The Settings line, typed with the place kept.
        assert_eq!(look_settings(&e.pieces[&1]).as_deref(), Some("texture 1023 4 soft 0.5"));
        let typed = with_look_settings(&e.pieces[&1], "sand square soft 1").unwrap();
        assert!(matches!(typed, Piece::Paint(Paint { look: 2, texture: None, square: true, place, .. }) if place == p.place), "{typed:?}");
        assert_eq!(Paint::of_look(Place::default(), 4).settings(), "dirt");
        // Wrong words.
        for bad in ["layer 1 grass", "terrain 2\nlayer 9 grass", "terrain 2\nlayer 0 grass", "terrain 2\nlayer 1 grass\nlayer 1 sand", "terrain 2\nlayer 1 texture 1023", "terrain 2\nlayer 1 sand repeat 0", "paint 1 texture 1023 4 soft 2 size 4 4 4", "paint 1 lava size 4 4 4"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
    }

    #[test]
    fn effects_read_write_and_check() {
        let text = "neo-rs level 1
start at 0 0 0
point 1 at 5 0 0
effect 2 1174 scale 3 at 1 2 3 turn 90 0 0
effect 3 500 once off at 0 0 0
event 4 enter do effect 3 start; move 2 1 2 wait; effect 2 stop
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        assert_eq!(e.pieces[&2], Piece::Effect(Effect { place: Place { at: [1.0, 2.0, 3.0], turn: [90.0, 0.0, 0.0], size: [1.0; 3] }, fx: 1174, scale: 3.0, once: false, off: false }));
        assert!(matches!(&e.pieces[&3], Piece::Effect(x) if x.once && x.off && x.scale == 1.0 && x.fx == 500));
        let Some(Piece::Event(ev)) = e.pieces.get(&4) else { panic!() };
        assert_eq!(ev.actions, vec![Action::Effect { id: 3, on: true }, Action::Move { id: 2, point: 1, seconds: 2.0, wait: true }, Action::Effect { id: 2, on: false }]);
        let again = e.write();
        assert!(again.contains("effect 2 1174 scale 3 at 1 2 3 turn 90 0 0
") && again.contains("effect 3 500 once off
"), "{again}");
        assert!(again.contains("do effect 3 start; move 2 1 2 wait; effect 2 stop"), "{again}");
        assert_eq!(Edits::parse(&again).0, e);
        // The Inspector's settings line, typed: the place kept.
        assert_eq!(look_settings(&e.pieces[&2]).as_deref(), Some("1174 scale 3"));
        let Ok(Piece::Effect(x)) = with_look_settings(&e.pieces[&2], "77 once") else { panic!() };
        assert_eq!((x.fx, x.scale, x.once, x.place.at), (77, 1.0, true, [1.0, 2.0, 3.0]));
        assert!(with_look_settings(&e.pieces[&2], "77 scale 40").is_err(), "a scale past 10");
        assert!(with_look_settings(&e.pieces[&2], "scale 2").is_err(), "no effect");
        // Checked: fine as it is; an off effect no event starts is a warning; start, stop or move of a non-effect an error.
        let (_, problems) = check(text, 91000, true);
        assert_eq!(problems, vec![]);
        let (_, problems) = check("neo-rs level 1
start at 0 0 0
effect 1 5 off at 0 0 0
", 91000, true);
        assert!(problems.len() == 1 && !problems[0].error && problems[0].message.contains("never plays"), "{problems:?}");
        let (_, problems) = check("neo-rs level 1
start at 0 0 0
point 1 at 0 0 0
point 2 at 0 0 5
event 3 enter do effect 1 start; move 2 1 1
", 91000, true);
        assert_eq!(problems.iter().filter(|p| p.error).count(), 2, "{problems:?}");
    }

    #[test]
    fn music_zones_music_stings_and_looping_sounds_read_write_and_check() {
        let text = "neo-rs level 1
start at 0 0 0
music 1207
point 1 at 5 0 0 sound 0 bank 405 radius 30 inner 5
point 2 at -5 0 0
musiczone 3 1077 at 0 0 40 turn 30 0 0 size 20 6 20
musiczone 4 off at 0 0 80 size 10 6 10
event 5 enter do music 735; sting 4; sound 142 2; sound 0 1 bank 405 stop; sound 3 bank 412 loop; wait 2; sound 3 bank 412 stop; music off; music back; sound 0 1 bank 405 loop
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let Piece::Point(p) = &e.pieces[&1] else { panic!() };
        assert_eq!(p.sound, Some(PointSound { cue: 0, bank: Some(405), radius: 30.0, inner: 5.0, volume: 1.0 }));
        assert_eq!(e.pieces[&3], Piece::MusicZone(MusicZone { place: Place { at: [0.0, 0.0, 40.0], turn: [30.0, 0.0, 0.0], size: [20.0, 6.0, 20.0] }, tune: Tune::Key(1077) }));
        assert!(matches!(&e.pieces[&4], Piece::MusicZone(z) if z.tune == Tune::Off));
        let Some(Piece::Event(ev)) = e.pieces.get(&5) else { panic!() };
        assert_eq!(
            ev.actions,
            vec![
                Action::Music(Some(Tune::Key(735))),
                Action::Sting(4),
                Action::Sound { cue: 142, at: Some(2), bank: None },
                Action::Loop { cue: 0, at: Some(1), bank: Some(405), on: false },
                Action::Loop { cue: 3, at: None, bank: Some(412), on: true },
                Action::Wait(2.0),
                Action::Loop { cue: 3, at: None, bank: Some(412), on: false },
                Action::Music(Some(Tune::Off)),
                Action::Music(None),
                Action::Loop { cue: 0, at: Some(1), bank: Some(405), on: true },
            ]
        );
        // Written and read back the same.
        let again = e.write();
        assert!(again.contains("point 1 at 5 0 0 sound 0 bank 405 radius 30 inner 5\n"), "{again}");
        assert!(again.contains("musiczone 3 1077 at 0 0 40 turn 30 0 0 size 20 6 20\n") && again.contains("musiczone 4 off at 0 0 80 size 10 6 10\n"), "{again}");
        assert!(again.contains("do music 735; sting 4; sound 142 2; sound 0 1 bank 405 stop; sound 3 bank 412 loop; wait 2; sound 3 bank 412 stop; music off; music back; sound 0 1 bank 405 loop\n"), "{again}");
        assert_eq!(Edits::parse(&again).0, e);
        // The banks its sounds name, each once, and what the banks hold.
        assert_eq!(e.sound_banks(), vec![405, 412]);
        assert_eq!((bank_family(347), bank_family(349), bank_family(412), bank_family(491)), ("the main bank: footsteps, landings, the world's, the items' and the screens' sounds", "Roberta's voice", "an area's sounds: torches, wind, creeks and waterfalls", "not a sound bank"));
        // The Inspector's settings line: the music, the place kept.
        assert_eq!(look_settings(&e.pieces[&3]).as_deref(), Some("1077"));
        let Ok(Piece::MusicZone(z)) = with_look_settings(&e.pieces[&3], "off") else { panic!() };
        assert_eq!((z.tune, z.place), (Tune::Off, e.pieces[&3].place()));
        assert!(with_look_settings(&e.pieces[&3], "").is_err(), "no music");
        // Fine as it is; the words' bounds are errors, a loop from a piece that isn't a point too.
        let (_, problems) = check(text, 91000, true);
        assert_eq!(problems, vec![]);
        for bad in ["event 1 enter do sting 19", "event 1 enter do sound 3 bank 12", "event 1 enter do sound 3 bank 491 loop", "event 1 enter do music", "musiczone 1 at 0 0 0", "point 1 at 0 0 0 sound 2 bank 300 radius 5"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        let (_, problems) = check("neo-rs level 1\nstart at 0 0 0\nmusiczone 1 off at 0 0 0 size 4 4 4\nevent 2 enter do sound 3 1 loop\n", 91000, true);
        assert!(problems.iter().any(|p| p.error && p.message.contains("point 1")), "{problems:?}");
    }

    #[test]
    fn sound_names_read_and_write() {
        let text = "neo-rs sounds 1\nsound 347 142 \"Chest open\"\nsound 405 0 \"Water \\\"fall\\\"\"\nsound 12 1 \"Not a bank\"\nsound 348 2\nrubbish\nsound 347 142 \"Chest, opened\"\n";
        let names = read_sound_names(text);
        assert_eq!(names.len(), 2, "{names:?}");
        assert_eq!(names[&(347, 142)], "Chest, opened");
        assert_eq!(names[&(405, 0)], "Water \"fall\"");
        let written = sound_names_text(&names);
        assert!(written.starts_with("neo-rs sounds 1\nsound 347 142 \"Chest, opened\"\n"), "{written}");
        assert_eq!(read_sound_names(&written), names);
    }

    #[test]
    fn movers_read_write_step_and_check() {
        let text = "neo-rs level 1
start at 0 0 0
solid 1 box at 0 0 10 size 4 0.5 4
add 2 model 909 4 at 5 0 0
effect 3 113 at 0 1 10
mover 4 slide 0 0 10 2 pause 1 smooth things 1 3 at 0 0 10 turn 90 0 0
mover 5 turn 360 8 loop things 2 at 5 0 0
mover 6 swing 30 4 things 7 at 0 6 20
solid 7 box at 0 0 20 size 3 0.5 3
mover 8 slide 0 4 0 1 once off things 9
add 9 model 909 4 at 0 0 30
event 10 box at 0 0 30 size 4 3 4 do mover 8 start wait; animate 9 play 2 wait; animate 2 loop -0.5; animate 9 time 1.5; animate 2 first; mover 4 stop; mover 5 back; animate 9 stop
";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let mover = |id: u32| match &e.pieces[&id] {
            Piece::Mover(m) => m.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!(
            mover(4),
            Mover { place: Place { at: [0.0, 0.0, 10.0], turn: [90.0, 0.0, 0.0], size: [1.0; 3] }, motion: MoverMotion::Slide([0.0, 0.0, 10.0]), seconds: 2.0, cycle: MoverCycle::Back, pause: 1.0, smooth: true, things: vec![1, 3], off: false }
        );
        assert!(matches!(mover(5), Mover { motion: MoverMotion::Turn(360.0), cycle: MoverCycle::Loop, .. }));
        assert!(matches!(mover(8), Mover { motion: MoverMotion::Slide([0.0, 4.0, 0.0]), cycle: MoverCycle::Once, off: true, .. }));
        let Some(Piece::Event(ev)) = e.pieces.get(&10) else { panic!() };
        assert_eq!(
            ev.actions,
            vec![
                Action::Mover { id: 8, go: MoverDo::Start, wait: true },
                Action::Animate { id: 9, object: false, how: AnimDo::Play(2.0), wait: true },
                Action::Animate { id: 2, object: false, how: AnimDo::Loop(-0.5), wait: false },
                Action::Animate { id: 9, object: false, how: AnimDo::Time(1.5), wait: false },
                Action::Animate { id: 2, object: false, how: AnimDo::First, wait: false },
                Action::Mover { id: 4, go: MoverDo::Stop, wait: false },
                Action::Mover { id: 5, go: MoverDo::Back, wait: false },
                Action::Animate { id: 9, object: false, how: AnimDo::Stop, wait: false },
            ]
        );
        // Written back the same, and read again the same.
        let again = e.write();
        for line in ["mover 4 slide 0 0 10 2 pause 1 smooth things 1 3 at 0 0 10 turn 90 0 0\n", "mover 5 turn 360 8 loop things 2 at 5 0 0\n", "mover 8 slide 0 4 0 1 once things 9 off\n"] {
            assert!(again.contains(line), "{line}{again}");
        }
        assert!(again.contains("do mover 8 start wait; animate 9 play 2 wait; animate 2 loop -0.5; animate 9 time 1.5; animate 2 first; mover 4 stop; mover 5 back; animate 9 stop"), "{again}");
        assert_eq!(Edits::parse(&again).0, e);
        // The Inspector's settings line, typed: the place kept.
        assert_eq!(look_settings(&e.pieces[&4]).as_deref(), Some("slide 0 0 10 2 pause 1 smooth things 1 3"));
        let Ok(Piece::Mover(x)) = with_look_settings(&e.pieces[&4], "turn 90 3 things 1") else { panic!() };
        assert_eq!((x.motion, x.seconds, x.things.clone(), x.place.at), (MoverMotion::Turn(90.0), 3.0, vec![1], [0.0, 0.0, 10.0]));
        let near = |a: Vec3, b: Vec3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3);
        // A slide along its own z (its yaw 90: the world's +x), eased, held a second at its end, and back.
        let m = mover(4);
        let rest = Place { at: [0.0, 0.0, 10.0], turn: [0.0; 3], size: [4.0, 0.5, 4.0] };
        let mut r = m.run();
        assert_eq!((m.ticks(), m.left(&r)), (120, Some(120)));
        for _ in 0..60 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &rest).at, [5.0, 0.0, 10.0]), "{:?}", m.carry(&r, &rest));
        for _ in 0..30 {
            m.step(&mut r);
        }
        // Eased: three quarters of the time is more than three quarters of the way.
        assert!(m.carry(&r, &rest).at[0] > 8.5 && m.carry(&r, &rest).at[0] < 9.0, "{:?}", m.carry(&r, &rest));
        for _ in 0..30 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &rest).at, [10.0, 0.0, 10.0]) && r.back && r.hold == 60, "{r:?}");
        assert_eq!(m.left(&r), Some(180));
        for _ in 0..60 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &rest).at, [10.0, 0.0, 10.0]) && r.hold == 0);
        for _ in 0..120 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &rest).at, [0.0, 0.0, 10.0]) && !r.back, "{r:?}");
        assert_eq!(m.carry(&r, &rest).size, rest.size);
        // Stopped, it holds; sent back, it goes the other way at once.
        m.act(&mut r, MoverDo::Stop);
        m.step(&mut r);
        assert_eq!(r.tick, 0);
        // (its pause at the start first, then 60 ticks out).
        m.act(&mut r, MoverDo::Start);
        for _ in 0..120 {
            m.step(&mut r);
        }
        m.act(&mut r, MoverDo::Back);
        m.step(&mut r);
        assert!(r.back && r.tick == 59, "{r:?}");
        // A looping turn about its up axis: a quarter in 2 s takes a point 1 along +x to -z, turned 90; whole laps go
        // on round.
        let m = mover(5);
        let mut r = m.run();
        for _ in 0..120 {
            m.step(&mut r);
        }
        let p = m.carry(&r, &Place { at: [6.0, 0.0, 0.0], ..Place::default() });
        assert!(near(p.at, [5.0, 0.0, -1.0]) && (p.turn[0] - 90.0).abs() < 1e-3, "{p:?}");
        for _ in 0..360 {
            m.step(&mut r);
        }
        assert_eq!((r.tick, r.laps, m.left(&r)), (0, 0.0, None));
        for _ in 0..120 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &Place { at: [6.0, 0.0, 0.0], ..Place::default() }).at, [5.0, 0.0, -1.0]));
        // A swing about its own x axis through its place: 30 degrees a quarter of the way through.
        let m = mover(6);
        let mut r = m.run();
        for _ in 0..60 {
            m.step(&mut r);
        }
        let p = m.carry(&r, &Place { at: [0.0, 0.0, 20.0], ..Place::default() });
        assert!(near(p.at, [0.0, 6.0 - 6.0 * 30f32.to_radians().cos(), 20.0 - 3.0]) && (p.turn[1] - 30.0).abs() < 1e-3, "{p:?}");
        assert!(near(m.point_at(m.along(&r), r.laps, [0.0, 0.0, 20.0]), p.at));
        // Once and off: stands until started, goes to its end and stays; back takes it to its start.
        let m = mover(8);
        let mut r = m.run();
        m.step(&mut r);
        assert_eq!((r.tick, m.left(&r)), (0, None));
        m.act(&mut r, MoverDo::Start);
        assert_eq!(m.left(&r), Some(60));
        for _ in 0..70 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &Place::default()).at, [0.0, 4.0, 0.0]) && !r.on, "{r:?}");
        m.act(&mut r, MoverDo::Back);
        assert_eq!(m.left(&r), Some(60));
        for _ in 0..70 {
            m.step(&mut r);
        }
        assert!(near(m.carry(&r, &Place::default()).at, [0.0; 3]) && !r.on);
        // Checked: fine as it is.
        let (_, problems) = check(text, 91000, true);
        assert_eq!(problems, vec![]);
        // A character carried, a mover action on a solid, an animate on a solid, a placed object in the user's own
        // world: errors. An off mover nothing starts, a move of a carried thing, a wait on a looping mover, a thing two
        // movers carry: warnings.
        let (_, problems) = check(
            "neo-rs level 1
start at 0 0 0
add 1 character 1026 3 at 0 0 5
solid 2 box at 0 0 10
point 3 at 0 0 20
add 8 model 909 4 at 5 0 5
mover 4 slide 1 0 0 1 off things 1 2 8
mover 5 turn 90 2 loop things 2
event 6 enter do mover 2 start; animate 2 play; animate object 7 play; move 8 3; mover 5 start wait
",
            91000,
            true,
        );
        let said = |error: bool, p: &str| problems.iter().any(|q| q.error == error && q.message.contains(p));
        assert!(said(true, "mover 4 carries 1, but piece 1 is a character"), "{problems:?}");
        assert!(said(true, "event 6 starts, stops or sends back mover 2, but piece 2 is a box"), "{problems:?}");
        assert!(said(true, "event 6 animates 2, but piece 2 is a box"), "{problems:?}");
        assert!(said(true, "event 6 animates placed object 7, but your own world"), "{problems:?}");
        assert!(said(false, "mover 4 starts stopped and no event starts it"), "{problems:?}");
        assert!(said(false, "event 6 moves 8, which mover 4 carries"), "{problems:?}");
        assert!(said(false, "event 6 waits for mover 5, which goes round"), "{problems:?}");
        assert!(said(false, "mover 5 carries 2, which mover 4 carries too"), "{problems:?}");
        assert_eq!(problems.len(), 8, "{problems:?}");
        // A disc world's own placed object may be animated there.
        let (_, problems) = check("neo-rs level 1\nevent 1 enter do animate object 7 loop 0.5\n", 909, false);
        assert_eq!(problems, vec![]);
        // Wrong words.
        for bad in [
            "mover 1 slide 0 0 0 2 things 2",
            "mover 1 swing 30 2 loop things 2",
            "mover 1 swing 200 2 things 2",
            "mover 1 turn 90 0 things 2",
            "mover 1 slide 1 0 0 2",
            "mover 1 spin 90 2 things 2",
            "mover 1 turn 90 2 pause -1 things 2",
            "event 1 enter do animate 2 dance",
            "event 1 enter do animate 2 play 0",
            "event 1 enter do animate 2 loop 20",
            "event 1 enter do animate 2 stop wait",
            "event 1 enter do mover 2 go",
            "event 1 enter do mover 2 stop wait",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
    }

    #[test]
    fn plants_read_back_paint_erase_and_fill() {
        let text = "neo-rs level 1\nplants 1 world 934 key 4 at 10 0 20 turn 90 0 0 size 8 3 8 spots 1 0 2 45 0.9 -1.5 0.25 0 -90 1\nplants 2 world 909 key 9 shade 80 90 100 128 fill 30 apart 1.5 size 20 3 10\n";
        let (e, errors) = Edits::parse(text);
        assert_eq!(errors, vec![]);
        let again = e.write();
        assert!(again.contains("plants 1 world 934 key 4 at 10 0 20 turn 90 0 0 size 8 3 8 spots 1 0 2 45 0.9 -1.5 0.25 0 -90 1\n"), "{again}");
        assert!(again.contains("plants 2 world 909 key 9 shade 80 90 100 128 fill 30 apart 1.5 size 20 3 10\n"), "{again}");
        assert_eq!(Edits::parse(&again).0, e);
        let Piece::Plants(p) = e.pieces[&1].clone() else { panic!() };
        // In the piece's frame, turned a quarter: its x runs along -z, its z along x; the yaw adds the piece's.
        let all = p.plants(1);
        assert_eq!(all.len(), 2);
        assert!(near(all[0].0[0], 12.0) && near(all[0].0[2], 19.0), "{all:?}");
        assert!(near(all[0].1, 135f32.to_radians()) && near(all[0].2, 0.9));
        // A fill: 30 spots in its area, each 1.5 or more apart, the same each time, from the key's scales.
        let Piece::Plants(f) = e.pieces[&2].clone() else { panic!() };
        let spots = f.fill_spots(2);
        assert_eq!(spots.len(), 30);
        assert_eq!(spots, f.fill_spots(2));
        assert_ne!(spots, f.fill_spots(3));
        for (i, a) in spots.iter().enumerate() {
            assert!(a.at[0].abs() <= 10.0 && a.at[2].abs() <= 5.0 && (0.6..=1.0).contains(&a.scale), "{a:?}");
            assert!(spots[i + 1..].iter().all(|b| (a.at[0] - b.at[0]).hypot(a.at[2] - b.at[2]) >= 1.5));
        }
        // The brush: a dab fills its circle to its density and no more, each plant apart from the rest, on the ground.
        let mut q = Plants::new(934, 4, [0.0, 2.0, 0.0], 4.0);
        let brush = PlantBrush { radius: 4.0, density: 20.0, apart: 1.0, scale: [0.8, 1.2] };
        let ground = |x: f32, _z: f32| 2.0 + 0.1 * x;
        let want = (20.0 * std::f32::consts::PI * 16.0 / 100.0).round() as usize;
        assert_eq!(q.paint([0.0, 2.0, 0.0], &brush, 7, &ground), want);
        assert_eq!(q.paint([0.0, 2.0, 0.0], &brush, 8, &ground), 0, "a full circle takes no more");
        for (i, s) in q.spots.iter().enumerate() {
            // Kept to hundredths.
            assert!(s.at[0].hypot(s.at[2]) <= 4.01 && (0.8..=1.2).contains(&s.scale), "{s:?}");
            assert!((s.at[1] - 0.1 * s.at[0]).abs() < 0.011, "on the ground: {s:?}");
            assert!(q.spots[i + 1..].iter().all(|b| (s.at[0] - b.at[0]).hypot(s.at[2] - b.at[2]) >= 0.98));
        }
        // Painted further out, the area grows to hold them; erased, those in the circle go.
        assert!(q.paint([10.0, 2.0, 0.0], &brush, 9, &ground) > 0);
        assert!(q.place.size[0] >= 2.0 * 13.0);
        let before = q.spots.len();
        let gone = q.erase(0.0, 0.0, 4.0);
        assert!(gone >= want && q.spots.len() == before - gone);
        // Read errors.
        for line in ["plants 1 world 934 key 15", "plants 1 world 934 key 4 fill 2001", "plants 1 world 934 key 4 spots 0 0 0 0 0", "plants 1 world 934 key 4 spots 0 0 0", "plants 1 key 4", "plants 1 world 934 key 4 shade 1 2 3"] {
            assert_eq!(Edits::parse(&format!("neo-rs level 1\n{line}\n")).1.len(), 1, "{line}");
        }
        // The checker: no plants, and plants of a world of the user's.
        let (_, problems) = check("neo-rs level 1\nplants 1 world 934 key 4 size 4 3 4\nplants 2 world 91001 key 4 fill 3 size 4 3 4\n", 91000, true);
        assert!(problems.iter().any(|q| !q.error && q.message.contains("plants 1 has no plants")), "{problems:?}");
        assert!(problems.iter().any(|q| q.error && q.message.contains("world 91001, which isn't a world of the disc")), "{problems:?}");
        assert_eq!(piece_word(&e.pieces[&1]), "plants");
        // The Settings line keeps the spots.
        let s = with_look_settings(&e.pieces[&1], "world 909 key 8 shade 1 2 3 4").unwrap();
        assert!(matches!(&s, Piece::Plants(x) if x.world == 909 && x.key == 8 && x.shade == [1, 2, 3, 4] && x.spots.len() == 2 && x.place == p.place));
        assert_eq!(look_settings(&e.pieces[&2]).as_deref(), Some("world 909 key 9 shade 80 90 100 128 fill 30 apart 1.5"));
    }

    #[test]
    fn the_ai_guide_has_the_shapes_rocks_paint_and_cut_words() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["paint", "steps", "cylinder", "cliff", "cave", "tunnel", "objects", "boxes", "square"] {
            assert!(guide.contains(&format!("`{w}")), "the guide has no `{w}`");
        }
    }

    #[test]
    fn the_hero_walks_onto_a_low_solid_and_is_stopped_by_a_high_one() {
        let r = crate::contact::HERO_RADIUS;
        let block = |h: f32| Solid { shape: Shape::Box, place: Place { at: [0.0, 0.0, 5.0], turn: [0.0; 3], size: [4.0, h, 4.0] }, invisible: false }.boxes();
        // Feet on the floor, half a radius in front of the box's near side (z 3).
        let start = [0.0, 0.0, 3.0 - r * 0.5];
        let mut p = start;
        resolve_solids(&mut p, &block(0.4), r, [0.0; 3]);
        assert_eq!(p, start, "a step 0.4 high is walked onto");
        let mut p = start;
        assert!(resolve_solids(&mut p, &block(1.0), r, [0.0; 3]).0);
        assert!(p[2] <= 3.0 - r + 1e-4, "a box 1.0 high is a wall: {p:?}");
        // Halfway up a ramp's slope as steep as the walking limit allows, at its top a box as high: walked onto.
        let ramp = Solid { shape: Shape::Ramp, place: Place { at: [0.0, 0.0, 0.0], turn: [0.0; 3], size: [4.0, 2.0, 4.3] }, invisible: false };
        let top = Solid { shape: Shape::Box, place: Place { at: [0.0, 0.0, 4.15], turn: [0.0; 3], size: [4.0, 2.0, 4.0] }, invisible: false };
        let boxes: Vec<BoxShape> = ramp.boxes().into_iter().chain(top.boxes()).collect();
        let z = 2.15 - r + 0.05;
        let mut p = [0.0, ramp.top(0.0, z, 10.0).unwrap().0, z];
        let before = p;
        resolve_solids(&mut p, &boxes, r, [0.0; 3]);
        assert!(p[2] >= before[2] - 1e-3, "not pushed back down the ramp: {before:?} -> {p:?}");
    }

    #[test]
    fn a_walker_goes_to_the_end_and_back_or_round() {
        let p = Path { place: Place::default(), points: vec![[0.0; 3], [8.0, 0.0, 0.0]], look: 0, width: 2.0, closed: false };
        let mut w = PathWalker::new(&p, [7.6, 0.0, 1.0]).unwrap();
        let n = w.route.len();
        assert_eq!(w.index, n - 1, "starts at the nearest sample");
        w.advance();
        assert_eq!((w.index, w.forward), (n - 2, false));
        for _ in 0..n {
            w.advance();
        }
        assert!(w.forward);
        let ring = Path { closed: true, points: vec![[0.0; 3], [8.0, 0.0, 0.0], [4.0, 0.0, 6.0]], ..p };
        let mut r = PathWalker::new(&ring, [0.0; 3]).unwrap();
        let m = r.route.len();
        r.index = m - 1;
        r.advance();
        assert_eq!(r.index, 0);
    }
}

/// The editor's Hierarchy groups and marks (docs/EDITOR-ROADMAP.md part 43).
#[cfg(test)]
mod group_tests {
    use super::*;

    const GROUPED: &str = "neo-rs level 1
group 10 \"Market\" lock
group 11 \"Stalls\" in 10 hide
add 1 model 909 4 at 1 2 3
name 1 \"Stall\"
editor 1 in 11
solid 2 box at 0 0 5 size 2 2 2
editor 2 in 10 lock
event 3 enter do text \"Hi\"
";

    #[test]
    fn groups_and_the_editors_marks_read_write_and_check() {
        let (e, errors) = Edits::parse(GROUPED);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.groups[&10], Group { name: "Market".into(), mark: Mark { group: None, hide: false, lock: true } });
        assert_eq!(e.groups[&11], Group { name: "Stalls".into(), mark: Mark { group: Some(10), hide: true, lock: false } });
        assert_eq!(e.marks[&1], Mark { group: Some(11), hide: false, lock: false });
        assert_eq!(e.marks[&2], Mark { group: Some(10), hide: false, lock: true });
        // Written back line for line, and read again the same.
        assert_eq!(e.write(), GROUPED);
        assert_eq!(Edits::parse(&e.write()).0, e);
        // Ids are shared: the next is after the groups'.
        assert_eq!(e.next_id(), 12);
        // What a group holds, and what its hide and lock reach.
        assert_eq!(e.ancestors(1), vec![11, 10]);
        assert_eq!(e.group_pieces(10), vec![1, 2]);
        assert_eq!(e.group_pieces(11), vec![1]);
        assert_eq!(e.groups_inside(10), vec![11]);
        assert!(e.hidden_in_view(1) && e.locked_in_view(1));
        assert!(!e.hidden_in_view(2) && e.locked_in_view(2));
        assert!(!e.hidden_in_view(3) && !e.locked_in_view(3) && e.in_group(3).is_none());
        // The game's pieces are the same as with no group or editor line at all.
        let plain: String = GROUPED.lines().filter(|l| !l.starts_with("group ") && !l.starts_with("editor ")).map(|l| format!("{l}\n")).collect();
        let (bare, errors) = Edits::parse(&plain);
        assert!(errors.is_empty());
        assert_eq!((&bare.pieces, &bare.names), (&e.pieces, &e.names));
        let problems = check(GROUPED, 91000, true).1;
        assert!(!problems.iter().any(|p| p.message.contains("group") || p.message.contains("editor")), "{problems:?}");
        // Moving things between groups: never a group into itself or what it holds.
        let mut m = e.clone();
        assert!(!m.set_group(10, Some(11)) && !m.set_group(10, Some(10)) && !m.set_group(1, Some(99)) && !m.set_group(99, None));
        assert!(m.set_group(3, Some(11)));
        assert_eq!(m.marks[&3], Mark { group: Some(11), ..Mark::default() });
        assert!(m.hidden_in_view(3));
        assert!(m.set_group(3, None));
        assert!(!m.marks.contains_key(&3), "a mark that says nothing goes");
        assert!(m.set_group(11, None) && m.in_group(11).is_none() && m.ancestors(1) == vec![11]);
        // A piece's own hide and lock.
        assert!(m.set_view(3, false, true) && m.marks[&3].hide && m.hidden_in_view(3));
        assert!(m.set_view(3, true, true) && m.set_view(3, false, false) && m.set_view(3, true, false));
        assert!(!m.marks.contains_key(&3));
        assert!(m.set_view(10, false, true) && m.groups[&10].mark.hide);
        // Ungrouped: what it held goes to the group it was in.
        let mut u = e.clone();
        assert!(u.ungroup(11) && !u.groups.contains_key(&11));
        assert_eq!(u.marks[&1].group, Some(10));
        assert!(u.write().contains("editor 1 in 10\n"));
        // A removed piece's mark goes with the tidy (its id may come again).
        u.pieces.remove(&2);
        u.tidy_marks();
        assert!(!u.marks.contains_key(&2));
        assert!(!u.write().contains("editor 2"));
    }

    #[test]
    fn old_files_read_and_write_as_before() {
        let text = "neo-rs level 1\nadd 1 model 909 4 at 1 2 3\nname 1 \"Stall\"\nsolid 2 box at 0 0 5 size 2 2 2\nevent 3 enter do text \"Hi\"\n";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty());
        assert!(e.groups.is_empty() && e.marks.is_empty());
        assert_eq!(e.write(), text);
        assert_eq!(e.next_id(), 4);
        // A file with only a group in it is kept.
        let g = Edits { groups: BTreeMap::from([(1, Group { name: "Empty".into(), mark: Mark::default() })]), ..Edits::default() };
        assert!(!g.is_empty());
        assert_eq!(g.write(), "neo-rs level 1\ngroup 1 \"Empty\"\n");
        assert_eq!(g.next_id(), 2);
        // Groups each after the group they are in, whatever their ids.
        let (e, errors) = Edits::parse("neo-rs level 1\ngroup 3 \"Inner\" in 5\ngroup 5 \"Outer\"\ngroup 4 \"Top\"\n");
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.write(), "neo-rs level 1\ngroup 4 \"Top\"\ngroup 5 \"Outer\"\ngroup 3 \"Inner\" in 5\n");
        assert_eq!(e.groups_in_order(), vec![4, 5, 3]);
        assert_eq!(layer_word(&Piece::Solid(Solid { shape: Shape::Ramp, place: Place::default(), invisible: true })), "solid");
    }

    #[test]
    fn bad_group_and_editor_lines_are_refused_and_checked() {
        for bad in [
            "group 0 \"A\"",
            "group 1 A",
            "group 1",
            "group 1 \"A\" in 1",
            "group 1 \"A\" hide hide",
            "group 1 \"A\" at 0 0 0",
            "group 1 \"A\" in",
            "group 1 \"A\"\ngroup 1 \"B\"",
            "add 1 model 909 4\ngroup 1 \"A\"",
            "group 1 \"A\"\nsolid 1 box",
            "editor 5 hide",
            "solid 1 box\neditor 1",
            "solid 1 box\neditor 1 in 2 in 3",
            "solid 1 box\neditor 1 hide\neditor 1 lock",
            "solid 1 box\neditor 1 hidden",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
            let (_, problems) = check(&format!("neo-rs level 1\n{bad}\n"), 91000, true);
            assert!(problems.iter().any(|p| p.error), "{bad}: {problems:?}");
        }
        // A group that isn't there, and groups inside each other: warnings with their lines.
        let text = "neo-rs level 1\nsolid 1 box\neditor 1 in 7\ngroup 2 \"A\" in 3\ngroup 3 \"B\" in 2\ngroup 4 \"C\" in 8\n";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let (_, problems) = check(text, 91000, true);
        let said = |line: usize, p: &str| problems.iter().any(|q| q.line == line && !q.error && q.message.contains(p));
        assert!(said(3, "piece 1 is in group 7, but there is no group 7"), "{problems:?}");
        assert!(said(4, "group 2 is in group 3, which is inside group 2"), "{problems:?}");
        assert!(said(5, "group 3 is in group 2, which is inside group 3"), "{problems:?}");
        assert!(said(6, "group 4 is in group 8, but there is no group 8"), "{problems:?}");
        // The editor shows them at the top, and the file keeps what it says.
        assert!(e.in_group(1).is_none() && e.in_group(2).is_none() && e.in_group(3).is_none() && e.in_group(4).is_none());
        assert_eq!(Edits::parse(&e.write()).0, e);
        assert_eq!(e.groups_in_order().len(), 3);
    }

    #[test]
    fn the_ai_guide_has_the_groups() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`group ID \"Name\" [in GROUP] [hide] [lock]`", "`editor ID [in GROUP] [hide]", "`hierarchy`", "`search WORDS`", "`group new [NAME]`", "`group put ID", "`group pick G`", "`ungroup G`", "`rename ID NAME`", "`hide ID [on|off]`", "`lock ID [on|off]`", "`fold G [on|off]`", "`layer hide|show WORD`", "`layers`", "`layers menu on|off`"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }
}

#[cfg(test)]
mod looks_tests {
    use super::*;

    const LOOKS: &str = "neo-rs level 1
lamp 1 colour 255 200 120 strength 2 radius 30 off at 0 3 0
lamp 2 at 10 2 0
hazezone 3 haze 120 140 160 0.6 depth 2000 fade 20 hero at 0 0 0 turn 30 0 0 size 10 6 8
hazezone 4 haze 1129 at 40 0 0 size 5 5 5
hazezone 5 haze off at -40 0 0 size 5 5 5
fall 6 look 1129 speed 12 sound 4 radius 30 inner 5 at 0 0 20 turn 90 0 0 size 6 10 2
fall 7 at 0 0 -20 size 4 8 0.5
event 8 box at 0 0 5 size 2 2 2 do show 1; hide 2
";

    #[test]
    fn lamps_haze_zones_and_falls_read_and_write() {
        let (e, errors) = Edits::parse(LOOKS);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.pieces[&1], Piece::Lamp(Lamp { place: Place { at: [0.0, 3.0, 0.0], turn: [0.0; 3], size: [1.0; 3] }, colour: [255, 200, 120], strength: 2.0, radius: 30.0, off: true }));
        assert!(matches!(&e.pieces[&2], Piece::Lamp(l) if l.colour == LAMP_COLOUR && l.strength == LAMP_STRENGTH && l.radius == LAMP_RADIUS && !l.off));
        let Piece::HazeZone(z) = e.pieces[&3] else { panic!() };
        assert_eq!(z.haze, Haze::Own { colour: [120, 140, 160], strength: 0.6, depth: 2000.0, tint: [0; 3], tint_strength: 0.0 });
        assert!(z.hero && z.fade == 20.0 && z.place.size == [10.0, 6.0, 8.0]);
        assert!(matches!(&e.pieces[&4], Piece::HazeZone(z) if z.haze == Haze::From(1129) && z.fade == HAZE_FADE && !z.hero));
        assert!(matches!(&e.pieces[&5], Piece::HazeZone(z) if z.haze == Haze::Off));
        let Piece::Fall(f) = e.pieces[&6] else { panic!() };
        assert_eq!((f.look, f.speed), (Some(1129), 12.0));
        assert_eq!(f.sound, Some(PointSound { cue: 4, bank: None, radius: 30.0, inner: 5.0, volume: 1.0 }));
        assert!(matches!(&e.pieces[&7], Piece::Fall(f) if f.look.is_none() && f.speed == FALL_SPEED && f.sound.is_none()));
        // Written and read back, the same.
        let (again, errors) = Edits::parse(&e.write());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(again, e);
        // What the Inspector shows and types.
        assert_eq!(look_settings(&e.pieces[&1]).as_deref(), Some("colour 255 200 120 strength 2 radius 30 off"));
        assert_eq!(look_settings(&e.pieces[&2]).as_deref(), Some(""));
        assert_eq!(look_settings(&e.pieces[&4]).as_deref(), Some("haze 1129"));
        assert_eq!(look_settings(&e.pieces[&7]).as_deref(), Some(""));
        assert!(look_settings(&e.pieces[&8]).is_none());
        let p = with_look_settings(&e.pieces[&7], "look 909 speed 3 sound 2 radius 10").unwrap();
        assert!(matches!(p, Piece::Fall(f) if f.look == Some(909) && f.speed == 3.0 && f.sound.is_some_and(|s| s.cue == 2) && f.place == e.pieces[&7].place()));
        assert!(with_look_settings(&e.pieces[&1], "radius 500").is_err());
        assert!(with_look_settings(&e.pieces[&3], "fade 10").is_err());
        // A fall's ends: the top of its back and the bottom of its front (turned a quarter, its front is +x).
        let (top, foot) = f.ends();
        assert!((top[0] + 1.0).abs() < 1e-4 && (top[1] - 10.0).abs() < 1e-4 && (top[2] - 20.0).abs() < 1e-4, "{top:?}");
        assert!((foot[0] - 1.0).abs() < 1e-4 && foot[1].abs() < 1e-4, "{foot:?}");
    }

    #[test]
    fn bad_looks_lines_are_errors() {
        for bad in [
            "lamp 1 strength 20 at 0 0 0",
            "lamp 1 radius 0.5",
            "lamp 1 colour 300 0 0",
            "hazezone 1 fade 5 size 2 2 2",
            "hazezone 1 haze 1 2 3 4 size 2 2 2",
            "fall 1 speed -1 size 2 2 2",
            "fall 1 sound 3 size 2 2 2",
            "fall 1 size 2 0 2",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert_eq!(errors.len(), 1, "{bad}: {errors:?}");
        }
    }

    #[test]
    fn lamps_are_shown_and_hidden_by_events() {
        let (_, problems) = check(LOOKS, 909, false);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
        assert!(!problems.iter().any(|p| p.message.contains("lamp 1")), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nlamp 1 off at 0 3 0\nevent 2 enter do hide 3\nfall 3 at 0 0 0 size 2 2 2\n", 909, false);
        assert!(problems.iter().any(|p| !p.error && p.message.starts_with("lamp 1 starts off")), "{problems:?}");
        assert!(problems.iter().any(|p| p.error && p.message.contains("shows or hides 3")), "{problems:?}");
    }

    #[test]
    fn lamp_light_follows_the_game_falloff() {
        let lamp = Lamp { place: Place { at: [0.0, 10.0, 0.0], ..Place::default() }, colour: [200, 100, 0], strength: 0.5, radius: 20.0, off: false };
        // Straight under it, 10 away (half the radius): full strength, facing it; facing away the same (both sides
        // are lit); side on, nothing.
        let l = lamp_light(&[lamp], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert_eq!(l, [100.0, 50.0, 0.0]);
        assert_eq!(lamp_light(&[lamp], [0.0, 0.0, 0.0], [0.0, -1.0, 0.0]), l);
        assert_eq!(lamp_light(&[lamp], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]), [0.0; 3]);
        // 14 away (0.7 of the radius): half way down the fall to 0.9 of it.
        let l = lamp_light(&[lamp], [0.0, -4.0, 0.0], [0.0, 1.0, 0.0]);
        assert!((l[0] - 50.0).abs() < 1e-3, "{l:?}");
        // From 0.9 of the radius out, and while it is off: nothing. Two lamps add up.
        assert_eq!(lamp_light(&[lamp], [0.0, -8.0, 0.0], [0.0, 1.0, 0.0]), [0.0; 3]);
        assert_eq!(lamp_light(&[Lamp { off: true, ..lamp }], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0; 3]);
        assert_eq!(lamp_light(&[lamp, lamp], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [200.0, 100.0, 0.0]);
        let e = lamp.entry();
        assert_eq!((e.kind, e.flag, e.zone, e.radius_sq, e.colour), (3, 0, LAMP_ZONE, 400.0, [200.0, 100.0, 0.0, 0.0]));
    }

    #[test]
    fn haze_zones_come_in_by_the_game_rule() {
        let z = HazeZone { place: Place { at: [0.0; 3], turn: [90.0, 0.0, 0.0], size: [10.0, 4.0, 2.0] }, haze: Haze::Off, fade: 50.0, hero: false };
        // Turned a quarter, its 10 wide runs along z.
        assert_eq!(z.weight([0.0, 2.0, 4.9]), 1.0);
        assert!((z.distance([3.0, 2.0, 0.0]) - 2.0).abs() < 1e-4);
        // SPEC-0028 section 11's test vectors: t at g = 1, 25.5 and 50 is 1, 0.5 and 0 (above its top, 4 high).
        assert!((z.weight([0.0, 5.0, 0.0]) - 1.0).abs() < 1e-4);
        assert!((z.weight([0.0, 29.5, 0.0]) - 0.5).abs() < 1e-4);
        assert!(z.weight([0.0, 54.0, 0.0]).abs() < 1e-4);
        assert_eq!(z.weight([0.0, 60.0, 0.0]), 0.0);
        // A fade of 1 or less: a hard edge.
        let hard = HazeZone { fade: 0.0, ..z };
        assert_eq!((hard.weight([0.0, 4.5, 0.0]), hard.weight([0.0, 5.5, 0.0])), (1.0, 0.0));
    }

    #[test]
    fn the_ai_guide_has_the_looks_pieces() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["lamp", "hazezone", "lightzone", "fall"] {
            assert!(guide.contains(&format!("`{w} ")), "the guide has no `{w}`");
        }
    }
}

/// Part 52 (docs/EDITOR-ROADMAP.md): skies, the sun, the ambient, light zones and flowing water.
#[cfg(test)]
mod light_tests {
    use super::*;

    const LIGHTS: &str = "neo-rs level 1
name \"Dusk\"
ground grass
sky 1300
sun 30 40 colour 255 200 150 strength 0.4
ambient 40 40 60
start at 0 0 0
water 1 wade flow 2.5 90 at 0 0 20 size 10 1 10
water 2 deep back 0 look 772 flow 4 at 20 0 0 size 10 1 10
water 3 wade at -20 0 0 size 4 1 4
lightzone 4 sun 0 90 ambient 20 20 30 light 1077 fade 8 at 0 0 40 turn 30 0 0 size 10 6 10
lightzone 5 ambient 200 100 100 at 0 0 -40 size 4 4 4
";

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        (0..3).all(|k| (a[k] - b[k]).abs() < 1e-3)
    }

    #[test]
    fn skies_suns_light_zones_and_flows_read_and_write() {
        let (e, errors) = Edits::parse(LIGHTS);
        assert!(errors.is_empty(), "{errors:?}");
        let l = e.level.as_ref().unwrap();
        assert_eq!((l.sky, sky_world(l.sky), sky_world(3)), (1300, Some(1300), None));
        assert_eq!(l.sun, Some(Sun { yaw: 30.0, pitch: 40.0, colour: [255, 200, 150], strength: 0.4 }));
        assert_eq!(l.ambient, Some([40, 40, 60]));
        assert!(matches!(&e.pieces[&1], Piece::Water(w) if w.flow == Some(Flow { speed: 2.5, turn: 90.0 }) && w.look.is_none()));
        assert!(matches!(&e.pieces[&2], Piece::Water(w) if w.flow == Some(Flow { speed: 4.0, turn: 0.0 }) && w.look == Some(772) && w.deep));
        assert!(matches!(&e.pieces[&3], Piece::Water(w) if w.flow.is_none()));
        let Piece::LightZone(z) = e.pieces[&4] else { panic!() };
        assert_eq!((z.sun, z.ambient, z.sets, z.fade), (Some(Sun { yaw: 0.0, pitch: 90.0, colour: SUN_COLOUR, strength: SUN_STRENGTH }), Some([20, 20, 30]), Some(1077), 8.0));
        assert!(matches!(&e.pieces[&5], Piece::LightZone(z) if z.sun.is_none() && z.sets.is_none() && z.fade == LIGHT_FADE));
        // Written and read back, the same.
        let text = e.write();
        assert!(text.contains("\nsky 1300\nsun 30 40 colour 255 200 150 strength 0.4\nambient 40 40 60\n"), "{text}");
        assert!(text.contains("water 1 wade flow 2.5 90 at 0 0 20"), "{text}");
        assert!(text.contains("lightzone 4 sun 0 90 ambient 20 20 30 light 1077 fade 8 at 0 0 40 turn 30 0 0 size 10 6 10\n"), "{text}");
        let (again, errors) = Edits::parse(&text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(again, e);
        // What the Inspector shows and types.
        assert_eq!(look_settings(&e.pieces[&5]).as_deref(), Some("ambient 200 100 100"));
        let p = with_look_settings(&e.pieces[&5], "sun 90 45 strength 1 fade 0").unwrap();
        assert!(matches!(p, Piece::LightZone(z) if z.sun.is_some_and(|s| s.strength == 1.0) && z.ambient.is_none() && z.fade == 0.0 && z.place == e.pieces[&5].place()));
        assert!(with_look_settings(&e.pieces[&5], "fade 3").is_err());
    }

    #[test]
    fn bad_light_lines_are_errors() {
        for bad in [
            "lightzone 1 fade 5 at 0 0 0 size 2 2 2",
            "lightzone 1 ambient 300 0 0 size 2 2 2",
            "lightzone 1 sun 0 45 fade 200 size 2 2 2",
            "sun 0 100",
            "sun 0 45 strength 3",
            "sun 0",
            "ambient 1 2",
            "sky 0",
            "water 1 wade flow 60 at 0 0 0",
            "water 1 wade flow 2 400 at 0 0 0",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert_eq!(errors.len(), 1, "{bad}: {errors:?}");
        }
        // The sun and the ambient are the user's worlds' own settings.
        let (_, problems) = check("neo-rs level 1\nsun 0 45\nambient 9 9 9\n", 909, false);
        assert_eq!(problems.iter().filter(|p| !p.error && p.message.contains("setting of the user's own worlds")).count(), 2, "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nname \"A\"\nsun 0 45\nambient 9 9 9\nstart at 0 0 0\n", 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn suns_shine_down_their_way() {
        let s = |yaw: f32, pitch: f32| Sun { yaw, pitch, colour: SUN_COLOUR, strength: SUN_STRENGTH }.travel();
        assert!(near(s(0.0, 90.0), [0.0, -1.0, 0.0]));
        assert!(near(s(0.0, 0.0), [0.0, 0.0, 1.0]));
        assert!(near(s(90.0, 0.0), [1.0, 0.0, 0.0]));
        let d = s(0.0, 30.0);
        assert!(near(d, [0.0, -0.5, 0.75f32.sqrt()]), "{d:?}");
        let e = Sun { yaw: 0.0, pitch: 90.0, colour: [255, 128, 0], strength: 0.5 }.entry();
        assert_eq!((e.kind, e.flag, e.zone, e.strength, e.colour), (2, 1, LAMP_ZONE, 0.5, [255.0, 128.0, 0.0, 0.0]));
    }

    #[test]
    fn the_ground_takes_the_lit_vertex_arithmetic() {
        assert_eq!(Lighting::of(None, None), None);
        // A sun alone: an ambient of 64, and the default sun (255 x 0.25) on a face toward it.
        let noon = Sun { yaw: 0.0, pitch: 90.0, colour: SUN_COLOUR, strength: SUN_STRENGTH };
        let l = Lighting::of(Some(noon), None).unwrap();
        assert!(near(l.at([0.0, 1.0, 0.0]), [127.75; 3]));
        assert!(near(l.at([0.0, -1.0, 0.0]), [64.0; 3]));
        assert!(near(l.at([1.0, 0.0, 0.0]), [64.0; 3]));
        // A face half turned to it takes half.
        let n = [0.0, 0.5f32.sqrt(), 0.5f32.sqrt()];
        assert!((l.at(n)[0] - (64.0 + 63.75 * 0.5f32.sqrt())).abs() < 1e-3);
        // Lit on both sides, a face turned away takes it too.
        assert!(near(l.at_either([0.0, -1.0, 0.0]), [127.75; 3]));
        // An ambient alone: every face alike.
        let a = Lighting::of(None, Some([30, 60, 90])).unwrap();
        assert!(near(a.at([0.0, 1.0, 0.0]), [30.0, 60.0, 90.0]) && a.sun.is_none());
    }

    #[test]
    fn light_zones_are_laid_over_the_world() {
        let place = Place { at: [0.0; 3], turn: [0.0; 3], size: [10.0, 4.0, 10.0] };
        let dark = LightZone { place, sun: None, ambient: Some([32, 32, 32]), sets: None, fade: 11.0 };
        // Inside, the zone's; 6 past its side (g = 6: half way along a fade of 11), half way; past the fade, the world's
        // or nothing.
        assert!(near(light_at(None, &[dark], [0.0, 1.0, 0.0]).unwrap().ambient, [32.0; 3]));
        assert!(near(light_at(None, &[dark], [11.0, 1.0, 0.0]).unwrap().ambient, [80.0; 3]));
        assert_eq!(light_at(None, &[dark], [20.0, 1.0, 0.0]), None);
        let world = Lighting::of(None, Some([100, 100, 100]));
        assert_eq!(light_at(world, &[dark], [20.0, 1.0, 0.0]), world);
        // An ambient-only zone keeps the world's sun; a zone's sun fades in from none along its own way.
        let noon = Sun { yaw: 0.0, pitch: 90.0, colour: SUN_COLOUR, strength: SUN_STRENGTH };
        let sunny = Lighting::of(Some(noon), None);
        let l = light_at(sunny, &[dark], [0.0, 1.0, 0.0]).unwrap();
        assert!(near(l.at([0.0, 1.0, 0.0]), [32.0 + 63.75; 3]));
        let lit = LightZone { sun: Some(noon), ambient: None, ..dark };
        let l = light_at(None, &[lit], [11.0, 1.0, 0.0]).unwrap();
        assert!(near(l.ambient, [96.0; 3]) && near(l.sun.unwrap().1, [127.5 * 0.25; 3]), "{l:?}");
        // A later zone over an earlier one.
        let red = LightZone { ambient: Some([200, 0, 0]), fade: 0.0, ..dark };
        assert!(near(light_at(None, &[dark, red], [0.0, 1.0, 0.0]).unwrap().ambient, [200.0, 0.0, 0.0]));
        assert!(near(light_at(None, &[red, dark], [0.0, 1.0, 0.0]).unwrap().ambient, [32.0; 3]));
        // A zone of light sets only gives the ground nothing.
        let sets = LightZone { ambient: None, sets: Some(1077), ..dark };
        assert_eq!(light_at(None, &[sets], [0.0, 1.0, 0.0]), None);
        // A character takes the last zone it is at least half in.
        assert_eq!(character_zone(&[dark, red], [0.0, 1.0, 0.0]), Some(&red));
        assert_eq!(character_zone(&[dark, red], [8.0, 1.0, 0.0]), Some(&dark));
        assert_eq!(character_zone(&[dark, red], [12.0, 1.0, 0.0]), None);
    }

    #[test]
    fn characters_take_the_sun_and_ambient_in_slots_0_and_1() {
        use crate::charlight::{Entry, Record, State};
        let noon = Sun { yaw: 0.0, pitch: 90.0, colour: [255, 0, 0], strength: 0.5 };
        assert_eq!(light_record(None, None), None);
        let r = light_record(Some(noon), None).unwrap();
        assert_eq!((r.a.len(), r.b.len(), r.c.len(), r.c[0].colour), (1, 0, 1, [64.0, 64.0, 64.0, 0.0]));
        // A world's own ungated record with an ambient and a flagged sun, then the user's: the user's win.
        let own = |kind: i32, flag: i32, colour: [f32; 4]| Entry { position: [0.0; 3], direction: [0.0, -1.0, 0.0], colour, kind, strength: 1.0, flag, radius: -1.0, radius_sq: -1.0, zone: 0 };
        let world = Record { gate: false, a: vec![own(2, 1, [0.0, 0.0, 255.0, 0.0])], b: Vec::new(), c: vec![own(1, 0, [9.0, 9.0, 9.0, 0.0])] };
        let mut s = State::default();
        s.walk(&[world, light_record(Some(noon), Some([10, 20, 30])).unwrap()], &[], [0.0; 3], &|_| true);
        s.fill();
        assert_eq!(s.slots[0].stored, [10.0, 20.0, 30.0, 0.0]);
        assert_eq!(s.slots[1].stored, [127.5, 0.0, 0.0, 0.0]);
        // Slots 2 and 3 keep the game's defaults.
        assert_eq!(s.slots[2].entry.map(|e| e.kind), Some(2));
    }

    #[test]
    fn a_flow_is_a_scroll_back_along_it() {
        // 6 units a second on a picture repeating every 8 units: 0.75 pictures a second, 0.0125 a pass.
        let f = Flow { speed: 6.0, turn: 0.0 };
        let s = f.scroll(0.125);
        assert!(s[0].abs() < 1e-6 && (s[1] + 0.0125).abs() < 1e-6, "{s:?}");
        let s = Flow { turn: 90.0, ..f }.scroll(0.125);
        assert!((s[0] + 0.0125).abs() < 1e-6 && s[1].abs() < 1e-6, "{s:?}");
        assert_eq!((f.text(), Flow { turn: -45.0, ..f }.text()), ("6".to_string(), "6 -45".to_string()));
    }

    #[test]
    fn the_world_light_is_typed_as_written() {
        let sun = Sun { yaw: 10.0, pitch: 50.0, colour: [255, 240, 200], strength: 0.3 };
        let t = world_light_text(Some(sun), Some([30, 30, 40]));
        assert_eq!(t, "sun 10 50 colour 255 240 200 strength 0.3 ambient 30 30 40");
        assert_eq!(world_light_from_text(&t), Ok((Some(sun), Some([30, 30, 40]))));
        assert_eq!(world_light_from_text(""), Ok((None, None)));
        assert_eq!(world_light_text(None, Some([1, 2, 3])), "ambient 1 2 3");
        assert!(world_light_from_text("sun 1").is_err() && world_light_from_text("moon 1 2").is_err());
    }
}

#[cfg(test)]
mod hazard_tests {
    use super::*;

    const HAZARDS: &str = "neo-rs level 1
point 1 at 0 0 -20
add 2 model 909 3 at 0 0 30
hazard 3 hurt 2 at 0 0 0
hazard 4 cylinder hurt 10 knock 1.5 status poison wait 0.3 at 10 0 0 size 6 2 6
hazard 5 status fire 8 once at 20 0 0
hazard 6 kill 1 at 30 0 0
hazard 7 deadly hot at 40 0 0 size 10 1 10
hazard 8 deadly water 1 at 50 0 0
hazard 9 drop 1 at 60 0 0
hazard 10 hurt 1 wait 0.0167 cycle 0.2 1.8 1 off at 70 0 0
hazard 11 hurt 5 swing 60 2 model 2 at 0 6 30 size 2 6 2
event 12 died spare do heal; go 91000 1
event 13 enter do checkpoint 1; control off; wait 1; control on; hazard 10; hazard 11 off
event 14 box at 0 0 -40 size 4 4 4 do hurt 3 knock 2 from 1; heal 20; status slow 30; status poison 0; drop 1; kill
";

    #[test]
    fn hazards_read_write_and_check() {
        let (edits, errors) = Edits::parse(HAZARDS);
        assert!(errors.is_empty(), "{errors:?}");
        let h = |id: u32| match edits.pieces.get(&id) {
            Some(Piece::Hazard(x)) => *x,
            _ => panic!("{id}"),
        };
        assert_eq!((h(3).hurt, h(3).wait, h(3).cylinder, h(3).place.size), (2, Some(HAZARD_WAIT), false, HAZARD_SIZE));
        assert_eq!((h(4).cylinder, h(4).hurt, h(4).knock, h(4).status, h(4).wait), (true, 10, 1.5, Some((2, -1)), Some(0.3)));
        assert_eq!((h(5).status, h(5).wait), (Some((7, 8)), None));
        assert_eq!(h(6).end, Some(HazardEnd::Kill(Some(1))));
        assert_eq!(h(7).end, Some(HazardEnd::Deadly { surface: 2, to: None }));
        assert_eq!(h(8).end, Some(HazardEnd::Deadly { surface: 8, to: Some(1) }));
        assert_eq!(h(9).end, Some(HazardEnd::Drop(1)));
        assert_eq!((h(10).cycle, h(10).off), (Some([0.2, 1.8, 1.0]), true));
        assert_eq!((h(11).swing, h(11).model), (Some([60.0, 2.0]), Some(2)));
        let ev = |id: u32| match edits.pieces.get(&id) {
            Some(Piece::Event(e)) => e.clone(),
            _ => panic!("{id}"),
        };
        assert_eq!(ev(12).trigger, Trigger::Died { spare: true });
        assert_eq!(ev(13).actions, vec![Action::Checkpoint(1), Action::Control(false), Action::Wait(1.0), Action::Control(true), Action::Hazard { id: 10, on: true }, Action::Hazard { id: 11, on: false }]);
        assert_eq!(
            ev(14).actions,
            vec![Action::Hurt { n: 3, knock: 2.0, from: Some(1) }, Action::HealBy(20), Action::Status { code: 3, seconds: 30 }, Action::Status { code: 2, seconds: 0 }, Action::Drop(1), Action::Kill]
        );
        // Written and read back the same.
        let w = edits.write();
        for line in ["hazard 3 hurt 2 size 4 3 4\n", "hazard 5 status fire 8 once at 20 0 0 size 4 3 4\n", "hazard 7 deadly hot at 40 0 0 size 10 1 10\n", "event 12 died spare do heal; go 91000 1\n", "status poison 0; drop 1; kill\n"] {
            assert!(w.contains(line), "{line} in {w}");
        }
        assert_eq!(Edits::parse(&w).0, edits);
        // The Inspector's settings.
        assert_eq!(look_settings(&edits.pieces[&4]).as_deref(), Some("cylinder hurt 10 knock 1.5 status poison wait 0.3"));
        let q = with_look_settings(&edits.pieces[&3], "status stun 2 once").unwrap();
        assert!(matches!(&q, Piece::Hazard(z) if z.status == Some((0, 2)) && z.wait.is_none() && z.place == h(3).place));
        // Lines it refuses.
        for bad in [
            "hazard 1 hurt -1",
            "hazard 1 hurt 10000",
            "hazard 1 knock 11",
            "hazard 1 status confusion",
            "hazard 1 status poison 4000",
            "hazard 1 kill drop 2",
            "hazard 1 deadly lava",
            "hazard 1 deadly hot hurt 2",
            "hazard 1 wait 700",
            "hazard 1 cycle 0 1",
            "hazard 1 swing 200 1",
            "event 1 enter do heal 0",
            "event 1 enter do hurt 2 knock 20",
            "event 1 enter do control maybe",
            "event 1 enter do status sleep",
        ] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\n{bad}\n"));
            assert!(!errors.is_empty(), "{bad}");
        }
        // The checker.
        let (_, problems) = check(
            "neo-rs level 1
add 1 character 1101 2 at 0 0 0
hazard 2 kill 5 model 1 at 0 0 10
hazard 3 at 0 0 20
hazard 4 knock 2 status slow at 0 0 30
hazard 5 hurt 2 off at 0 0 40
event 6 died spare do text \"Up you get\"
event 7 enter do checkpoint 1; hazard 1; hurt 0 knock 1; hurt 1 from 99
",
            91000,
            true,
        );
        let said = |w: &str| problems.iter().any(|p| p.message.contains(w));
        for w in [
            "model names an added model",
            "hazard 2 sends the hero to point 5",
            "hazard 3 does nothing",
            "hazard 4's knock pushes nothing",
            "hazard 5 starts off",
            "spares the hero (died spare) but doesn't heal",
            "puts the hero's start or fall at point 1",
            "hazard names a hazard line",
            "hurt 0 pushes nothing",
            "pushes the hero away from 99",
        ] {
            assert!(said(w), "{w}: {problems:?}");
        }
    }

    #[test]
    fn a_hazard_runs_as_the_game_s_trigger_callbacks() {
        let (edits, _) = Edits::parse(HAZARDS);
        let h = |id: u32| match edits.pieces.get(&id) {
            Some(Piece::Hazard(x)) => *x,
            _ => panic!("{id}"),
        };
        let hits = |x: &Hazard, from: u64, to: u64, inside: &dyn Fn(u64) -> bool| {
            let mut run = HazardRun::default();
            (from..to).filter_map(|t| run.step(x, t, inside(t), x.working(t)).map(|hit| (t, hit))).collect::<Vec<_>>()
        };
        // SPEC-0057 TV-A7 and TV-T1: 2 HP, then 0.5 s, while the hero stays: hits on ticks 100, 131, 162, ...
        let a = hits(&h(3), 100, 170, &|_| true);
        assert_eq!(a.iter().map(|x| x.0).collect::<Vec<_>>(), vec![100, 131, 162]);
        assert_eq!(a[0].1, HazardHit { hurt: 2, ..HazardHit::default() });
        // TV-D2: the zone helper's 10 HP, 0.3 s and a 1-tick sleep: 100, 119, 138.
        assert_eq!(hits(&h(4), 100, 140, &|_| true).iter().map(|x| x.0).collect::<Vec<_>>(), vec![100, 119, 138]);
        // A wait of 0: every tick of overlap (TV-T2).
        let every = Hazard { wait: Some(0.0), ..h(3) };
        assert_eq!(hits(&every, 0, 5, &|_| true).len(), 5);
        // TV-T3: once a visit; a new visit after leaving starts a new run.
        let once = hits(&h(5), 100, 600, &|t| (100..400).contains(&t) || t >= 500);
        assert_eq!(once.iter().map(|x| x.0).collect::<Vec<_>>(), vec![100, 500]);
        assert_eq!(once[0].1.status, Some((7, 8)));
        // TV-A5: the kill branch: the kill on the touch, the move to its point 60 ticks on.
        let kill = hits(&h(6), 100, 200, &|t| t < 105);
        assert_eq!(kill, vec![(100, HazardHit { kill: true, ..HazardHit::default() }), (160, HazardHit { moved: Some(1), ..HazardHit::default() })]);
        // A plain kill waits as any run; a drop sends the hero to its point.
        assert!(hits(&Hazard { end: Some(HazardEnd::Kill(None)), ..h(3) }, 0, 1, &|_| true)[0].1.kill);
        assert_eq!(hits(&h(9), 0, 1, &|_| true)[0].1.drop, Some(1));
        // Deadly ground has no runs (it is play's ground rule).
        assert!(hits(&h(7), 0, 100, &|_| true).is_empty());
        // A cycle of 0.2 s on and 1.8 s off from 1 s, a run waiting 1 tick (the 864 vents: 1 HP every 2 ticks, TV-V1):
        // hits on ticks 60, 62, ..., 70 and 180, ..., 190.
        let vent = h(10);
        assert!(!vent.working(59) && vent.working(60) && vent.working(71) && !vent.working(72) && vent.working(180));
        let v = hits(&vent, 0, 240, &|_| true);
        assert_eq!(v.len(), 12);
        assert_eq!((v[0].0, v[1].0, v[5].0, v[6].0), (60, 62, 70, 180));
        // Switched off, nothing.
        let mut run = HazardRun::default();
        assert!(run.step(&vent, 60, true, false).is_none() && !run.busy());
    }

    #[test]
    fn a_hazard_swings_from_the_middle_of_its_top() {
        let (edits, _) = Edits::parse(HAZARDS);
        let Some(Piece::Hazard(x)) = edits.pieces.get(&11) else { panic!() };
        // 60 degrees each way over 2 s: the far point at 0.5 s.
        assert!(x.angle(0).abs() < 1e-4 && (x.angle(30) - 60.0).abs() < 1e-3 && (x.angle(90) + 60.0).abs() < 1e-3);
        // Its pivot (the middle of its top, at y 12) stays; its foot swings out toward -z (turned about the world's x).
        let p = x.swung(&x.place, 30);
        let pivot = p.point([0.0, 6.0, 0.0]);
        assert!(length(sub(pivot, [0.0, 12.0, 30.0])) < 1e-3, "{pivot:?}");
        let foot = p.at;
        assert!((foot[1] - 9.0).abs() < 1e-3 && (foot[2] - (30.0 - 6.0 * 60f32.to_radians().sin())).abs() < 1e-3, "{foot:?}");
        assert!(x.contains(30, foot) && !x.contains(0, foot) && x.contains(0, [0.0, 6.0, 30.0]));
        // Its model swings with it.
        let Some(Piece::Added(m)) = edits.pieces.get(&2) else { panic!() };
        let q = x.swung(&m.place, 30);
        assert!(length(sub(q.at, x.swung(&Place { size: [1.0; 3], ..m.place }, 30).at)) < 1e-4);
        assert_eq!(x.swung(&m.place, 0), m.place);
    }

    #[test]
    fn the_hero_dying_sets_off_died_events() {
        let (edits, _) = Edits::parse(HAZARDS);
        let events: Vec<(u32, &Event)> = edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(e) = p { Some((id, e)) } else { None }).collect();
        let mut run = EventRun::default();
        // The first step runs the enter event (13); a step never runs a died event.
        assert_eq!(run.step(events.iter().copied(), [0.0, 0.0, 100.0], &[], |_, _| true), vec![13]);
        assert!(run.step(events.iter().copied(), [0.0, 0.0, 100.0], &[], |_, _| true).is_empty());
        // The death hook: event 12 starts and spares the hero; while its actions run, a second death starts nothing
        // but still spares him; a died event whose tests fail neither starts nor spares.
        assert_eq!(run.died(events.iter().copied(), &[], |_, _| true), (vec![12], true));
        assert!(run.has_run(12));
        assert_eq!(run.died(events.iter().copied(), &[12], |_, _| true), (vec![], true));
        assert_eq!(run.died(events.iter().copied(), &[], |_, _| false), (vec![], false));
        // Once a visit: spent after its first run, but it still spares him while its own actions run.
        let once = Event { once: Once::Visit, ..events.iter().find(|(id, _)| *id == 12).unwrap().1.clone() };
        let mut run = EventRun::default();
        assert_eq!(run.died([(12, &once)], &[], |_, _| true).0, vec![12]);
        assert_eq!(run.died([(12, &once)], &[12], |_, _| true), (vec![], true));
        assert_eq!(run.died([(12, &once)], &[], |_, _| true), (vec![], false));
    }

    #[test]
    fn the_ai_guide_has_the_hazards() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`hazard ", "`died", "`hurt ", "`status ", "`checkpoint ", "`control ", "`drop ", "`kill"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn the_ai_guide_has_the_plants() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`plants ID world", "`--level-catalog foliage", "`plants at ", "`plants erase ", "`plants world PACK"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn the_ai_guide_has_the_ground_textures() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`layer N LOOK", "`texture PACK G`", "`--level-catalog texture", "`repeat S`", "`soft E`", "`texture world PACK", "`texture at ", "`texture erase ", "`texture weights ", "`paint texture PACK"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn the_ai_guide_has_the_play_test() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`play here`", "`play point ID`", "`fly [on|off]`", "`god [on|off]`", "`fire ID`", "`reset level`", "`test watch`", "`test log`", "`test panel on|off`"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn the_ai_guide_has_the_script_logic() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`leave ", "`enters ", "`hit ", "`hp hero", "`near ", "`hero tor", "`chance ", "`time ", "`movie N seen", "`if ", "`else`", "`end`", "`repeat ", "`meanwhile`", "`{money}`"] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    const LOGIC: &str = "neo-rs level 1
point 1 at 0 0 10
add 2 character 754 0 at 5 0 5
event 3 leave box at 0 0 0 size 4 3 4 do text \"bye\"
event 4 enters 2 cylinder at 10 0 0 size 6 3 6 once do text \"in\"
event 5 hit box at 0 0 20 size 2 2 2 if hero tor do if hp hero < 5 and near 1 3; heal; else; text \"fine\"; end; repeat 3; add n 1; end; meanwhile; wait 2; text \"later\"; end; text \"now {n}\"
event 6 when if time >= 30 and movie 4 seen and chance 50 and hero roberta do text \"late\"
";

    #[test]
    fn script_logic_reads_writes_and_checks() {
        let (e, errors) = Edits::parse(LOGIC);
        assert_eq!(errors, vec![]);
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(ev) => ev.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!(ev(3).trigger, Trigger::Leave);
        assert_eq!(ev(3).place.size, [4.0, 3.0, 4.0]);
        assert_eq!((ev(4).trigger, ev(4).shape), (Trigger::Enters(2), Shape::Cylinder));
        assert_eq!(ev(5).trigger, Trigger::Hit);
        assert_eq!(ev(5).tests, vec![Test::Hero(0)]);
        assert_eq!(ev(5).actions[0], Action::If(vec![Test::HeroHp { op: Op::Lt, n: 5 }, Test::Near { id: 1, r: 3.0 }]));
        assert_eq!(ev(5).actions[2..5], [Action::Else, Action::Text("fine".into()), Action::End]);
        assert_eq!(ev(5).actions[5], Action::Repeat(3));
        assert_eq!(ev(5).actions[8], Action::Meanwhile);
        assert_eq!(ev(6).tests, vec![Test::Time { op: Op::Ge, s: 30 }, Test::Movie { n: 4, seen: true }, Test::Chance(50), Test::Hero(1)]);
        let text = e.write();
        let (again, errors) = Edits::parse(&text);
        assert_eq!(errors, vec![]);
        assert_eq!(again, e);
        assert!(text.contains("event 3 leave box size 4 3 4 do text \"bye\"\n"), "{text}");
        assert!(text.contains("event 4 enters 2 cylinder at 10 0 0 size 6 3 6 once do"), "{text}");
        assert!(text.contains("do if hp hero < 5 and near 1 3; heal; else; text \"fine\"; end; repeat 3; add n 1; end; meanwhile; wait 2;"), "{text}");
        // The checker: a chance on a when is rolled each tick; nothing else is wrong.
        let (_, problems) = check(LOGIC, 91000, true);
        assert!(problems.iter().any(|q| !q.error && q.message.contains("chance is rolled again")), "{problems:?}");
        assert!(!problems.iter().any(|q| q.error), "{problems:?}");
        // Blocks that don't match, a character that isn't one, near nothing.
        let bad = "neo-rs level 1\npoint 1 at 0 0 0\nevent 2 enters 1 box at 0 0 0 size 2 2 2 do else; end; if near 9 2; text \"a\"; else; else; end; repeat 2; heal\n";
        let (_, problems) = check(bad, 91000, true);
        let has = |error: bool, s: &str| problems.iter().any(|q| q.error == error && q.message.contains(s));
        assert!(has(true, "enters names an added character"), "{problems:?}");
        assert!(has(true, "else that isn't in an if"), "{problems:?}");
        assert!(has(true, "end that closes nothing"), "{problems:?}");
        assert!(has(true, "has two elses"), "{problems:?}");
        assert!(has(true, "near names a point"), "{problems:?}");
        assert!(has(false, "repeat has no end"), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nevent 1 enter do set hp 3; text \"{hp}\"\n", 91000, true);
        assert!(problems.iter().any(|q| !q.error && q.message.contains("shows the game's own number")), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\nevent 1 enter do text \"{money} {hp} {maxhp} {time} {coins}\"\n", 91000, true);
        assert_eq!(problems.iter().filter(|q| q.message.contains("a value no event sets")).count(), 1, "{problems:?}");
        assert!(problems.iter().any(|q| q.message.contains("{coins}")), "{problems:?}");
        for line in ["do repeat 0", "do repeat 101", "if chance 101 do heal", "if near 1 0 do heal", "if hero bob do heal", "if movie 3 maybe do heal", "do if do heal"] {
            let (_, errors) = Edits::parse(&format!("neo-rs level 1\nevent 1 when {line}\n"));
            assert_eq!(errors.len(), 1, "{line}: {errors:?}");
        }
    }

    /// The actions a queue runs as the game's runner takes them (its waits aside): each `if` by `holds`, each `repeat`
    /// and `meanwhile` unfolded; a meanwhile's block is given back on its own, as its lane would run it.
    fn unfold(actions: &[Action], holds: &dyn Fn(&[Test]) -> bool) -> (Vec<Action>, Vec<Vec<Action>>) {
        let mut queue: std::collections::VecDeque<Action> = closed(actions).into();
        let mut ran = Vec::new();
        let mut lanes = Vec::new();
        while let Some(a) = queue.pop_front() {
            match a {
                Action::If(t) => branch(&mut queue, holds(&t)),
                Action::Repeat(n) => repeat(&mut queue, n),
                Action::Meanwhile => {
                    let body: Vec<Action> = take_block(&mut queue).into();
                    lanes.push(unfold(&body, holds).0);
                }
                Action::Else | Action::End => {}
                a => ran.push(a),
            }
        }
        (ran, lanes)
    }

    #[test]
    fn blocks_run_as_the_queue_unfolds_them() {
        let t = |s: &str| Action::Text(s.into());
        let flag = |f: u32| Action::If(vec![Test::Flag { flag: f, on: true }]);
        let on = |flags: &'static [u32]| move |ts: &[Test]| ts.iter().all(|t| matches!(t, Test::Flag { flag, .. } if flags.contains(flag)));
        // An if inside an if, each with its else.
        let nested = [flag(1), t("a"), flag(2), t("b"), Action::Else, t("c"), Action::End, Action::Else, t("d"), Action::End, t("e")];
        assert_eq!(unfold(&nested, &on(&[1, 2])).0, [t("a"), t("b"), t("e")]);
        assert_eq!(unfold(&nested, &on(&[1])).0, [t("a"), t("c"), t("e")]);
        assert_eq!(unfold(&nested, &on(&[2])).0, [t("d"), t("e")]);
        // No else: the block is passed over.
        assert_eq!(unfold(&[flag(1), t("a"), Action::End, t("b")], &on(&[])).0, [t("b")]);
        // A repeat inside a repeat.
        let add = Action::Add { name: "n".into(), n: 1 };
        let (ran, _) = unfold(&[Action::Repeat(3), add.clone(), Action::Repeat(2), t("x"), Action::End, Action::End, t("done")], &on(&[]));
        assert_eq!(ran.iter().filter(|a| **a == add).count(), 3);
        assert_eq!(ran.iter().filter(|a| **a == t("x")).count(), 6);
        assert_eq!(ran[..3], [add.clone(), t("x"), t("x")]);
        assert_eq!(ran.last(), Some(&t("done")));
        // A meanwhile's block runs on its own lane; the rest goes on at once.
        let (ran, lanes) = unfold(&[t("a"), Action::Meanwhile, Action::Wait(2.0), t("b"), Action::End, t("c")], &on(&[]));
        assert_eq!(ran, [t("a"), t("c")]);
        assert_eq!(lanes, vec![vec![Action::Wait(2.0), t("b")]]);
        // Queued blocks are closed: stray words go, open blocks end.
        assert_eq!(
            closed(&[Action::Else, t("a"), Action::End, flag(1), t("b"), Action::Else, t("c"), Action::Else, t("d")]),
            [t("a"), flag(1), t("b"), Action::Else, t("c"), t("d"), Action::End]
        );
        // A repeat stops copying at the queue's most.
        let mut q: std::collections::VecDeque<Action> = std::iter::repeat_n(t("x"), 200).chain([Action::End]).collect();
        repeat(&mut q, 100);
        assert_eq!(q.len(), QUEUE_MOST);
    }

    #[test]
    fn leave_enters_and_hit_events_run_when_they_should() {
        let (edits, _) = Edits::parse(LOGIC);
        let events: Vec<(u32, &Event)> = edits.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(e) = p { Some((id, e)) } else { None }).filter(|(id, _)| *id != 6).collect();
        let mut run = EventRun::default();
        let ok = |_: u32, _: &Event| true;
        let here = [0.0, 0.0, 0.0];
        let away = [10.0, 0.0, 40.0];
        // The first step: he stands in the leave area and the character in its area; nothing runs.
        assert!(run.step(events.iter().copied(), here, &[Happening::Inside(4)], ok).is_empty());
        // The character steps out; then the hero leaves as it comes back in.
        assert!(run.step(events.iter().copied(), here, &[], ok).is_empty());
        assert_eq!(run.step(events.iter().copied(), away, &[Happening::Inside(4)], ok), vec![3, 4]);
        assert!(run.step(events.iter().copied(), away, &[Happening::Inside(4)], ok).is_empty(), "not again while it stays");
        run.step(events.iter().copied(), away, &[], ok);
        assert!(run.step(events.iter().copied(), away, &[Happening::Inside(4)], ok).is_empty(), "event 4 runs once a visit");
        // A hit on its area.
        assert_eq!(run.step(events.iter().copied(), away, &[Happening::Hit(5)], ok), vec![5]);
        assert!(run.step(events.iter().copied(), away, &[Happening::Hit(5)], ok).is_empty(), "not again in the same blow");
        assert!(run.step(events.iter().copied(), away, &[Happening::Hit(3)], ok).is_empty());
        assert_eq!(run.step(events.iter().copied(), away, &[Happening::Hit(5)], ok), vec![5], "a new blow");
        // Walked in and taken out: not a leave. Walked in and out: a leave.
        run.step(events.iter().copied(), here, &[], ok);
        run.arrived(events.iter().copied(), away);
        assert!(run.step(events.iter().copied(), away, &[], ok).is_empty());
        run.step(events.iter().copied(), here, &[], ok);
        assert_eq!(run.step(events.iter().copied(), away, &[], |_, _| false), Vec::<u32>::new(), "its tests fail as he leaves");
        run.step(events.iter().copied(), here, &[], ok);
        assert_eq!(run.step(events.iter().copied(), away, &[], ok), vec![3]);
    }

    const PARTY: &str = "neo-rs level 1
breakable 1 732 3 element water at 0 0 6
breakable 2 732 3 once after 1 element any at 0 0 9
breakable 3 732 3 at 0 0 12
event 4 enter do swap free; switch roberta effects fade; equip 165; equip 163 shield; equip none armour tor; charge weapon 50; charge 163 -10
event 5 used do add uses 1
event 6 used 51 instead if mote weapon leaf do text \"No potions here\"
event 7 when if mote shield water and mote armour none do swap locked; switch tor
";

    #[test]
    fn the_hero_the_party_and_motes_read_write_and_run() {
        let (e, errors) = Edits::parse(PARTY);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(Edits::parse(&e.write()), (e.clone(), vec![]));
        let b = |id: u32| match &e.pieces[&id] {
            Piece::Breakable(b) => b.element,
            _ => panic!(),
        };
        assert_eq!((b(1), b(2), b(3)), (Some(4), Some(0), None));
        let ev = |id: u32| match &e.pieces[&id] {
            Piece::Event(x) => x.clone(),
            _ => panic!(),
        };
        assert_eq!(
            ev(4).actions,
            vec![
                Action::Swap(2),
                Action::Switch { hero: 1, effects: true, fade: true },
                Action::Equip { mote: Some(165), word: 2, hero: None },
                Action::Equip { mote: Some(163), word: 1, hero: None },
                Action::Equip { mote: None, word: 0, hero: Some(0) },
                Action::Charge { mote: None, word: 2, n: 50 },
                Action::Charge { mote: Some(163), word: 2, n: -10 },
            ]
        );
        assert_eq!(ev(5).trigger, Trigger::Used { item: None, instead: false });
        assert_eq!((ev(6).trigger, ev(6).tests), (Trigger::Used { item: Some(51), instead: true }, vec![Test::Mote { word: 2, element: 2 }]));
        assert_eq!(ev(7).tests, vec![Test::Mote { word: 1, element: 4 }, Test::Mote { word: 0, element: 0 }]);
        // Words that aren't these.
        for bad in [
            "breakable 1 732 3 element nova at 0 0 0",
            "breakable 1 732 3 element none at 0 0 0",
            "event 1 enter do equip 98",
            "event 1 enter do charge 160 0",
            "event 1 enter do charge armour 10001",
            "event 1 enter do switch lupe",
            "event 1 enter do swap open",
            "event 1 enter if mote weapon any do heal",
        ] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        // A use that goes through runs the plain events; one taken runs the instead events for that item.
        let events: Vec<(u32, &Event)> = e.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(x) = p { Some((id, x)) } else { None }).collect();
        let mut run = EventRun::default();
        let none = |_: u32, _: &Event| false;
        run.step(events.iter().copied(), [0.0; 3], &[], none);
        let ok = |_: u32, _: &Event| true;
        assert_eq!(run.step(events.iter().copied(), [0.0; 3], &[Happening::Used { item: 51, instead: false }], ok), vec![5, 7]);
        assert_eq!(run.step(events.iter().copied(), [0.0; 3], &[Happening::Used { item: 51, instead: true }], ok), vec![6]);
        assert!(run.step(events.iter().copied(), [0.0; 3], &[Happening::Used { item: 52, instead: true }], |id, _| id != 7).is_empty());
        // The checker: a switch to Roberta with no swap mode set, and a Mote's use waited for.
        let (_, problems) = check("neo-rs level 1\nevent 1 enter do switch roberta\nevent 2 used 160 do heal\n", 91000, true);
        let says = |w: &str| problems.iter().any(|p| !p.error && p.message.contains(w));
        assert!(says("no event sets the swap mode") && says("a Mote is never used"), "{problems:?}");
        let (_, problems) = check(PARTY, 91000, true);
        assert!(problems.iter().all(|p| !p.message.contains("swap mode")), "{problems:?}");
    }

    #[test]
    fn the_ai_guide_has_the_party_words() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        for w in ["`switch ", "`swap ", "`equip ", "`charge ", "`used", "`mote ", "element "] {
            assert!(guide.contains(w), "the guide has no {w}");
        }
    }

    #[test]
    fn climbing_pieces_read_write_and_give_the_climbing_code_its_records() {
        let text = "neo-rs level 1
ladder 1 at 0 0 9.75 turn 180 0 0 size 1.6 6 0.5
climbwall 2 solid at 20 0 0
climbwall 3 at 20 8 0
climbwall 4 at 26 0 0
climbwall 5 ceiling model 9 at 40 5 0 size 4 1 20
ledge 6 solid at 60 0 0 size 6 5 2
ledge 7 at 65 0 0 size 4 5 2
grabline 8 at 80 5 0
add 9 model 909 4 at 40 6 0
anchor 10 at 100 14 20
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(e.pieces[&1], Piece::Climb(Climb { place: Place { at: [0.0, 0.0, 9.75], turn: [180.0, 0.0, 0.0], size: LADDER_SIZE }, kind: ClimbKind::Ladder, solid: false, model: None }));
        assert!(matches!(&e.pieces[&2], Piece::Climb(Climb { kind: ClimbKind::Wall, solid: true, place, .. }) if place.size == CLIMB_WALL_SIZE));
        assert!(matches!(&e.pieces[&5], Piece::Climb(Climb { kind: ClimbKind::Ceiling, model: Some(9), solid: false, .. })));
        assert!(matches!(&e.pieces[&8], Piece::Climb(Climb { kind: ClimbKind::Line, place, .. }) if place.size == LINE_SIZE));
        assert!(matches!(&e.pieces[&10], Piece::Climb(Climb { kind: ClimbKind::Anchor, place, .. }) if place.size == [1.0; 3]));
        // Written and read back the same; an anchor's line has no size.
        let written = e.write();
        assert!(written.contains("climbwall 5 ceiling model 9 at 40 5 0 size 4 1 20"), "{written}");
        assert!(written.contains("anchor 10 at 100 14 20\n"), "{written}");
        assert_eq!(Edits::parse(&written).0.pieces, e.pieces);
        assert!(Edits::parse("neo-rs level 1\nanchor 1 solid at 0 0 0\n").1.len() == 1, "an anchor isn't solid");
        assert!(Edits::parse("neo-rs level 1\nladder 1 ceiling at 0 0 0\n").1.len() == 1, "only a climb wall is a ceiling");
        let Ok(Piece::Climb(c)) = with_look_settings(&e.pieces[&2], "ceiling model 9") else { panic!() };
        assert_eq!((c.kind, c.solid, c.model, c.place), (ClimbKind::Ceiling, false, Some(9), e.pieces[&2].place()));
        assert_eq!(look_settings(&e.pieces[&6]).as_deref(), Some("solid"));
        // The solid ones' boxes are met as a solid box's.
        let Piece::Climb(wall) = &e.pieces[&2] else { panic!() };
        assert!(wall.solid_box().is_some_and(|s| s.invisible && s.top(20.0, 0.0, 100.0).is_some_and(|t| (t.0 - 8.0).abs() < 1e-4)));

        let r = climb_records(&e);
        let n = |p: &crate::climb::Panel| p.n();
        let near = |a: Vec3, b: Vec3| length(sub(a, b)) < 1e-4;
        // The ladder: its face (type -3, facing -z after the turn, U x V = n) and its top above it.
        let ladder: Vec<_> = r.panels.iter().enumerate().filter(|(_, (id, _))| *id == 1).map(|(k, (_, p))| (k, *p)).collect();
        assert_eq!(ladder.len(), 2);
        let (fk, f) = ladder[0];
        let (tk, t) = ladder[1];
        assert!(f.kind == -3 && near(n(&f), [0.0, 0.0, -1.0]) && near(cross([f.u[0], f.u[1], f.u[2]], [f.v[0], f.v[1], f.v[2]]), n(&f)));
        assert!(near(n(&t), [0.0, 1.0, 0.0]) && f.links[2] == Some(tk) && t.links[0] == Some(fk));
        assert!((f.lv - 6.0).abs() < 1e-4 && (f.lu - 1.6).abs() < 1e-4 && (t.lv - 0.5).abs() < 1e-4);
        // The game's ladder grab takes it from 1 in front of the face (z 9.5), facing and pushing into it.
        let rails: Vec<crate::ladder::Rail> = r.panels.iter().filter(|(_, p)| p.kind == -3).map(|(_, p)| crate::ladder::Rail { normal: p.normal, u: p.u, v: p.v, lu: p.lu, lv: p.lv }).collect();
        let into = [0.0, 0.0, 1.0];
        assert_eq!(crate::ladder::grab(&rails, [0.0, 0.0, 8.5], into, into, 1.0, false), Some(0));
        assert_eq!(crate::ladder::grab(&rails, [0.0, 0.0, 8.5], [0.0, 0.0, -1.0], into, 1.0, false), None);
        // The climb walls: 3 stands on 2 in its plane (2 has no top record, 2's link 2 is 3), 4 is beside 2 (links 1 and
        // 3), and the wall grab takes 2 from in front of it.
        let of = |id: u32| r.panels.iter().position(|(i, p)| *i == id && p.normal[1].abs() < 0.5).unwrap();
        let (w2, w3, w4) = (of(2), of(3), of(4));
        assert_eq!(r.panels.iter().filter(|(i, _)| *i == 2).count(), 1);
        assert_eq!((r.panels[w2].1.links[2], r.panels[w3].1.links[0]), (Some(w3), Some(w2)));
        assert_eq!((r.panels[w2].1.links[1], r.panels[w4].1.links[3]), (Some(w4), Some(w2)));
        assert!(r.panels[w3].1.links[2].is_some_and(|k| r.panels[k].1.normal[1] > 0.99), "3's top record is above it");
        let panels: Vec<crate::climb::Panel> = r.panels.iter().map(|(_, p)| *p).collect();
        let back = [0.0, 0.0, -1.0];
        assert_eq!(crate::climb::grab_wall(&panels, [19.0, 0.0, 2.0], back, back, 1.0), Some(w2));
        // The ceiling faces down and is taken hold of from under it.
        let c5 = r.panels.iter().position(|(i, _)| *i == 5).unwrap();
        assert!(near(n(&r.panels[c5].1), [0.0, -1.0, 0.0]));
        assert_eq!(crate::climb::grab_ceiling(&panels, [40.0, 2.0, 0.0]), Some(c5));
        // The ledges: 6's edge at its top front (height 5, run along +x) is offered to a hero against its face, and
        // 7 is joined at its end.
        assert_eq!(r.edges.len(), 2);
        let (id, e6, next, prev) = r.edges[0];
        assert_eq!((id, next, prev, r.edges[1].3), (6, Some(1), None, Some(0)));
        assert!(near(e6.start, [57.0, 5.0, 1.0]) && (e6.h([60.0, 2.0, 2.0]) - 4.75).abs() < 1e-4 && (e6.along([60.0, 2.0, 2.0]) - 3.0).abs() < 1e-4);
        assert!(crate::ledge::offered(&e6, [60.0, 2.0, 1.0 + crate::contact::HERO_RADIUS], crate::contact::HERO_RADIUS, false));
        assert!(!crate::ledge::offered(&e6, [60.0, 2.0, -3.0], crate::contact::HERO_RADIUS, false), "not from behind");
        // The grab line runs along +z from its start; the anchor is its point.
        let (_, line) = r.lines[0];
        assert!(near(line.u, [0.0, 0.0, 1.0]) && line.length == 20.0 && line.radius == 0.25);
        assert!(line.reaches([80.0, 2.0, 3.0]) && !line.reaches([80.0, 2.0, 15.0]));
        assert_eq!(r.anchors, vec![(10, [100.0, 14.0, 20.0])]);
        // The checker: a look that isn't an added model, a short ladder, a narrow wall.
        let (_, probs) = check("neo-rs level 1\nladder 1 model 2 at 0 0 0 size 1.6 3 0.5\nclimbwall 2 at 9 0 0 size 2 6 1\n", 91000, true);
        assert!(probs.iter().any(|p| p.error && p.message.contains("model names an added model")), "{probs:?}");
        assert!(probs.iter().any(|p| !p.error && p.message.contains("at least 4.75 high")), "{probs:?}");
        assert!(probs.iter().any(|p| !p.error && p.message.contains("2.5 or wider")), "{probs:?}");
    }

    #[test]
    fn puzzle_pieces_read_write_and_check() {
        let text = "neo-rs level 1
start at 0 0 -10
add 1 model 1023 0 at 0 0 10
add 2 model 1023 1 at 0 0 10
block 3 room 8 6 at 0 0 4 size 2 1.5 9
plate 4 model 1 on 2 blocks stays at 0 0 8
hitswitch 5 stays at 4 0 0
statue 6 start 270 at -4 0 0
gate 7 seconds 2 by 4 5 6 at 0 0 12
gate 8 swing 90 open model 1 at 6 0 12 size 3 4 0.5
reaction 9 idle 1 react 2 speed 2 at 8 0 0
point 10 at 0 0 0
event 11 switched 7 on if switch 4 on and gate 7 open and facing 6 0 do block 3 home; block 3 to 10; gate 8 shut wait; flip 5 off; turn 6 by 90 wait; turn 6 to 0; turn 6; react 9 wait
event 12 switched 5 do flip 4 toggle
";
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Piece::Puzzle(b) = &e.pieces[&3] else { panic!() };
        assert_eq!(b.kind, PuzzleKind::Block { room: Some([8.0, 6.0]) });
        assert_eq!(b.place.size, [2.0, 1.5, 2.0], "a block's depth is its width");
        assert_eq!(b.block_size(), (2.0, 1.5));
        let Piece::Puzzle(p) = &e.pieces[&4] else { panic!() };
        assert_eq!((p.kind.clone(), p.model, p.other, p.place.size), (PuzzleKind::Plate { by: Press::Blocks, stays: true }, Some(1), Some(2), PLATE_SIZE));
        assert!(matches!(&e.pieces[&5], Piece::Puzzle(Puzzle { kind: PuzzleKind::Switch { stays: true }, .. })));
        assert!(matches!(&e.pieces[&6], Piece::Puzzle(Puzzle { kind: PuzzleKind::Statue { start: 270.0, step: STATUE_STEP }, .. })));
        let Piece::Puzzle(g) = &e.pieces[&7] else { panic!() };
        assert_eq!(g.kind, PuzzleKind::Gate { way: None, seconds: 2.0, open: false, by: vec![4, 5, 6] });
        // A gate is a once mover carrying its box (by its own id) and its model: sunk its height, or swung about its
        // left edge; an open one starts at its end.
        let m = g.gate_mover(vec![7]).unwrap();
        assert_eq!((m.motion, m.cycle, m.off, m.ticks()), (MoverMotion::Slide([0.0, -4.0, 0.0]), MoverCycle::Once, true, 120));
        assert_eq!(g.gate_run(&m).tick, 0);
        assert_eq!(g.solid().map(|s| (s.invisible, s.place)), Some((true, g.place)));
        let Piece::Puzzle(g8) = &e.pieces[&8] else { panic!() };
        let m8 = g8.gate_mover(vec![8, 1]).unwrap();
        assert_eq!((m8.motion, m8.place.at), (MoverMotion::Turn(90.0), [4.5, 0.0, 12.0]));
        assert_eq!(g8.gate_run(&m8).tick, m8.ticks());
        assert!(matches!(&e.pieces[&9], Piece::Puzzle(Puzzle { kind: PuzzleKind::Reaction { speed: 2.0 }, model: Some(1), other: Some(2), .. })));
        let Piece::Event(ev) = &e.pieces[&11] else { panic!() };
        assert_eq!(ev.trigger, Trigger::Switched { id: 7, on: Some(true) });
        assert_eq!(ev.tests, vec![Test::Switch { id: 4, on: true }, Test::Gate { id: 7, open: true }, Test::Facing { id: 6, degrees: 0 }]);
        assert_eq!(
            ev.actions,
            vec![
                Action::Block { id: 3, go: BlockDo::Home },
                Action::Block { id: 3, go: BlockDo::To(10) },
                Action::Gate { id: 8, go: GateDo::Shut, wait: true },
                Action::Flip { id: 5, on: Some(false) },
                Action::Turn { id: 6, to: false, degrees: Some(90.0), wait: true },
                Action::Turn { id: 6, to: true, degrees: Some(0.0), wait: false },
                Action::Turn { id: 6, to: false, degrees: None, wait: false },
                Action::React { id: 9, wait: true },
            ]
        );
        assert!(matches!(&e.pieces[&12], Piece::Event(Event { trigger: Trigger::Switched { id: 5, on: None }, .. })));
        // Written as read.
        let out = e.write();
        assert_eq!(Edits::parse(&out).0, e, "{out}");
        assert!(out.contains("block 3 room 8 6 at 0 0 4 size 2 1.5 2"), "{out}");
        assert!(out.contains("plate 4 model 1 on 2 blocks stays at 0 0 8 size 2 0.2 2"), "{out}");
        assert!(out.contains("gate 8 model 1 swing 90 open at 6 0 12 size 3 4 0.5"), "{out}");
        assert!(out.contains("reaction 9 idle 1 react 2 speed 2 at 8 0 0 size 2 2 2"), "{out}");
        assert!(out.contains("event 11 switched 7 on if switch 4 on and gate 7 open and facing 6 0 do"), "{out}");
        // The Inspector's settings line.
        let Ok(Piece::Puzzle(s)) = with_look_settings(&e.pieces[&6], "start 90 step 90") else { panic!() };
        assert_eq!((s.kind, s.place), (PuzzleKind::Statue { start: 90.0, step: 90.0 }, Place { at: [-4.0, 0.0, 0.0], turn: [0.0; 3], size: STATUE_SIZE }));
        assert!(with_look_settings(&e.pieces[&9], "idle 1").is_err(), "a reaction needs both models");
        assert!(Edits::parse("neo-rs level 1\nstatue 1 step 0 at 0 0 0\n").1.len() == 1);
        // The checker: what each names, a gate nothing opens, a plate for blocks with no block, a statue that never
        // faces as placed, a facing it never comes to.
        assert!(check(text, 91000, true).1.iter().all(|p| !p.error), "{:?}", check(text, 91000, true).1);
        let bad = "neo-rs level 1
point 1 at 0 0 0
plate 2 blocks model 1 at 0 0 0
gate 3 by 1 at 0 0 5
gate 4 at 0 0 9
statue 5 start 10 at 4 0 0
reaction 6 idle 1 react 7 at 8 0 0
event 8 switched 1 if switch 3 on and facing 5 0 and gate 2 open do block 2 home; gate 5 open; flip 5; turn 2; react 3
";
        let probs = check(bad, 91000, true).1;
        for want in [
            "plate 2's look is 1, but piece 1 is a point",
            "gate 3 is opened by 1, but piece 1 is a point",
            "gate 4 has no switches",
            "plate 2 is pressed only by blocks",
            "statue 5 never faces as its line puts it",
            "reaction 6 plays the clip of 1, but piece 1 is a point",
            "event 8 waits for 1 to be switched",
            "event 8 tests switch 3, but piece 3 is a gate",
            "event 8 tests gate 2, but piece 2 is a plate",
            "event 8 tests whether statue 5 faces 0",
            "event 8 moves block 2, but piece 2 is a plate",
            "event 8 opens or shuts gate 5",
            "event 8 flips 5, but piece 5 is a statue",
            "event 8 turns 2",
            "event 8 sets off 3",
        ] {
            assert!(probs.iter().any(|p| p.message.contains(want)), "no \"{want}\" in {probs:?}");
        }
    }
}

/// Part 57: co-op and online with edits.
#[cfg(test)]
mod coop_tests {
    use super::*;

    fn events_of(text: &str) -> Vec<(u32, Event)> {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        e.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(ev) = p { Some((id, ev.clone())) } else { None }).collect()
    }

    /// Part 87: mode pieces, `mode ID on|off` and `button` triggers read, written back and checked.
    #[test]
    fn buttons_and_modes_read_write_and_check() {
        let text = "neo-rs level 1
mode 1 camera fixed controls none at 0 20 0 turn 0 90 0
mode 2 camera follow 8 fov 60 controls aim hide hold turn 0 25 0
mode 3 camera above at 0 0 0
event 4 box at 0 0 5 size 4 4 4 do mode 1 on
event 5 button jump mode 1 do add presses 1
event 6 button CIRCLE hold 1.5 do mode 1 off
event 7 button items do mode 2 on; mode 3 off
event 8 button use hold 0.25 mode 2 do wait 1
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let mode = |id| match edits.pieces.get(&id) {
            Some(Piece::Mode(m)) => m.clone(),
            p => panic!("{p:?}"),
        };
        let ev = |id| match edits.pieces.get(&id) {
            Some(Piece::Event(e)) => e.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!(
            mode(1),
            Mode { place: Place { at: [0.0, 20.0, 0.0], turn: [0.0, 90.0, 0.0], size: [1.0; 3] }, camera: Some(ModeCamera::Fixed), distance: MODE_DISTANCE, fov: CAMERA_FOV, controls: Some(ModeControls::Still), hide: false, hold: false, lives: None, lives_hit: false, score: None, prizes: Vec::new() }
        );
        let m2 = mode(2);
        assert_eq!((m2.camera, m2.distance, m2.fov, m2.controls, m2.hide, m2.hold, m2.place.turn), (Some(ModeCamera::Follow), 8.0, 60.0, Some(ModeControls::Aim), true, true, [0.0, 25.0, 0.0]));
        assert_eq!((mode(3).camera, mode(3).controls), (Some(ModeCamera::Above), None));
        assert_eq!(ev(5).trigger, Trigger::Button { button: 0, hold_ms: None, mode: Some(1) });
        assert_eq!(ev(6).trigger, Trigger::Button { button: 1, hold_ms: Some(1500), mode: None });
        assert_eq!(ev(8).trigger, Trigger::Button { button: 2, hold_ms: Some(250), mode: Some(2) });
        assert_eq!(ev(7).actions, vec![Action::Mode { id: 2, on: true }, Action::Mode { id: 3, on: false }]);
        assert!(!ev(5).trigger.has_area());
        // Written back by the actions' words, and read again the same.
        let w = edits.write();
        for line in [
            "mode 1 camera fixed controls none at 0 20 0 turn 0 90 0\n",
            "mode 2 camera follow 8 fov 60 controls aim hide hold turn 0 25 0\n",
            "mode 3 camera above\n",
            "event 5 button jump mode 1 do add presses 1\n",
            "event 6 button attack hold 1.5 do mode 1 off\n",
            "event 7 button items do mode 2 on; mode 3 off\n",
            "event 8 button talk hold 0.25 mode 2 do wait 1\n",
        ] {
            assert!(w.contains(line), "{line:?} not in\n{w}");
        }
        assert_eq!(Edits::parse(&w).0.pieces, edits.pieces);
        // The Inspector's settings.
        let p2 = Piece::Mode(m2.clone());
        assert_eq!(look_settings(&p2).as_deref(), Some("camera follow 8 fov 60 controls aim hide hold"));
        assert_eq!(with_look_settings(&p2, "camera side 30 controls move").unwrap(), Piece::Mode(Mode { camera: Some(ModeCamera::Side), distance: 30.0, fov: CAMERA_FOV, controls: Some(ModeControls::Move), hide: false, hold: false, ..m2 }));
        assert_eq!(piece_word(&p2), "mode");
        // Checked: mode 3 is never turned on; the rest is right.
        let (_, problems) = check(text, 91000, true);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
        assert!(problems.iter().any(|p| p.message == "mode 3 is never on: no event has mode 3 on"), "{problems:?}");
        assert!(!problems.iter().any(|p| p.message.starts_with("mode 1") || p.message.starts_with("mode 2")), "{problems:?}");
        let (_, problems) = check("neo-rs level 1\npoint 2 at 0 0 0\nevent 1 button jump mode 2 do mode 9 on\nmode 3 at 0 0 0\nevent 4 enter do mode 3 on\n", 91000, true);
        let said = |p: &str| problems.iter().any(|q| q.message.contains(p));
        assert!(said("event 1 counts its button only while mode 2 is on, but piece 2 is a point"), "{problems:?}");
        assert!(said("event 1 turns mode 9 on or off, but there is no piece 9"), "{problems:?}");
        assert!(said("mode 3 takes nothing over"), "{problems:?}");
        // Wrong words.
        for bad in [
            "event 1 button start do wait 1",
            "event 1 button do wait 1",
            "event 1 button jump hold 0 do wait 1",
            "event 1 button jump hold 700 do wait 1",
            "event 1 button jump mode do wait 1",
            "mode 1 camera sky at 0 0 0",
            "mode 1 camera above 0.5 at 0 0 0",
            "mode 1 fov 200 at 0 0 0",
            "mode 1 controls fly at 0 0 0",
            "mode 1 at 0 0 0 hide",
            "event 1 enter do mode 1 maybe",
            "event 1 enter do mode on",
        ] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        // The buttons by word, by PS2 button, any case.
        assert_eq!([button_of("jump"), button_of("CROSS"), button_of("use"), button_of("l1"), button_of("guard"), button_of("r2"), button_of("left"), button_of("start")], [Some(0), Some(0), Some(2), Some(4), Some(4), Some(7), Some(12), None]);
        assert_eq!(BUTTON_WORDS.iter().enumerate().map(|(k, _)| button_word(k as u8)).collect::<Vec<_>>(), BUTTON_WORDS.to_vec());
        assert_eq!((hold_ticks(1500), hold_ticks(250), hold_ticks(1)), (90, 15, 1));
    }

    /// Part 87: a button trigger runs on each press, a hold once it has lasted (not again till it is let go), and a
    /// mode's only while the mode is on.
    #[test]
    fn button_triggers_run_on_presses_and_holds() {
        let events = events_of("neo-rs level 1\nevent 1 button jump do add a 1\nevent 2 button jump mode 9 do add b 1\nevent 3 button attack hold 0.5 do add c 1\nevent 4 button talk hold 0.1 mode 9 once do add d 1\n");
        let all = || events.iter().map(|(id, e)| (*id, e));
        let ok = |_: u32, _: &Event| true;
        let mut run = EventRun::default();
        let mut step = |h: &[Happening]| run.step(all(), [0.0; 3], h, ok);
        assert!(step(&[]).is_empty());
        assert_eq!(step(&[Happening::Button(0)]), vec![1]);
        assert_eq!(step(&[Happening::Button(0)]), vec![1], "each press runs it");
        assert_eq!(step(&[Happening::Button(0), Happening::ModeOn(9)]), vec![1, 2]);
        assert!(step(&[Happening::Button(1), Happening::Held(0), Happening::ModeOn(9)]).is_empty(), "held isn't pressed");
        // A hold of 0.5 s: 30 ticks.
        for _ in 0..29 {
            assert!(step(&[Happening::Held(1)]).is_empty());
        }
        assert_eq!(step(&[Happening::Held(1)]), vec![3]);
        for _ in 0..40 {
            assert!(step(&[Happening::Held(1)]).is_empty(), "once a hold");
        }
        assert!(step(&[]).is_empty());
        for _ in 0..29 {
            assert!(step(&[Happening::Held(1)]).is_empty());
        }
        assert_eq!(step(&[Happening::Held(1)]), vec![3], "again after it was let go");
        // A mode's hold: counted only while the mode is on, from the start when it comes back on.
        for _ in 0..5 {
            assert!(step(&[Happening::Held(2), Happening::ModeOn(9)]).is_empty());
        }
        assert!(step(&[Happening::Held(2)]).is_empty());
        for _ in 0..5 {
            assert!(step(&[Happening::Held(2), Happening::ModeOn(9)]).is_empty());
        }
        assert_eq!(step(&[Happening::Held(2), Happening::ModeOn(9)]), vec![4]);
        // `once`: not again this visit.
        assert!(step(&[]).is_empty());
        for _ in 0..12 {
            assert!(step(&[Happening::Held(2), Happening::ModeOn(9)]).is_empty());
        }
        // Tests that fail hold a press off.
        let mut run = EventRun::default();
        assert!(run.step(all(), [0.0; 3], &[Happening::Button(0)], |_, _| false).is_empty());
    }

    /// Part 87: the AI guide's section on buttons and modes, before "The world", with every word they read, and its
    /// example level reading with no problem.
    #[test]
    fn the_ai_guide_has_buttons_and_modes() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let at = guide.find("### Buttons and modes").expect("the section");
        assert!(at < guide.find("## The world").unwrap());
        let section = &guide[at..guide.find("## The world").unwrap()];
        let cameras = MODE_CAMERAS.map(|w| format!("camera {w}"));
        let controls = MODE_CONTROLS.map(|w| format!("controls {w}"));
        let others = ["hide", "hold", "fov", "mode ID on", "mode ID off", "event ID button BUTTON", "pad JUMP", "mode"].map(String::from);
        for w in BUTTON_WORDS.iter().map(|w| w.to_string()).chain(cameras).chain(controls).chain(others) {
            assert!(section.contains(&format!("`{w}")), "the section has no `{w}`");
        }
        let example = section.split("```").nth(1).expect("its example");
        let (_, problems) = check(&format!("neo-rs level 1\nstart at 0 0 0\n{}", example.trim()), 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
    }

    /// Part 87: each mode camera's view, the stick's ways on its screen, and what each mode's controls leave.
    #[test]
    fn mode_cameras_and_controls() {
        let near = |a: Vec3, b: Vec3| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        let feet = [5.0, 0.0, 5.0];
        let base = Mode::new(Place { at: [0.0, 20.0, 0.0], turn: [0.0, 90.0, 0.0], size: [1.0; 3] });
        assert_eq!(base.camera_view(feet, 0.0), None, "no camera: the hero's own");
        // Fixed: at its place, looking along its turn (pitch 90: straight down, +z up the screen).
        let v = Mode { camera: Some(ModeCamera::Fixed), ..base.clone() }.camera_view(feet, 0.0).unwrap();
        assert!(near(v.eye, [0.0, 20.0, 0.0]) && near(v.axes[2], [0.0, -1.0, 0.0]) && near(v.axes[1], [0.0, 0.0, 1.0]), "{v:?}");
        assert!((v.focal - Camera { place: base.place, fov: CAMERA_FOV }.focal()).abs() < 1e-3);
        let (f, l) = screen_rows(v.axes[1], v.axes[2]);
        assert!(near(f, [0.0, 0.0, 1.0]) && near(l, [1.0, 0.0, 0.0]), "{f:?} {l:?}");
        // Above: its distance over the hero's middle, its yaw up the screen.
        let above = Mode { camera: Some(ModeCamera::Above), distance: 10.0, place: Place { turn: [90.0, 0.0, 0.0], ..base.place }, ..base.clone() };
        let v = above.camera_view(feet, 0.0).unwrap();
        assert!(near(v.eye, [5.0, MODE_LOOK_UP + 10.0, 5.0]) && near(v.axes[2], [0.0, -1.0, 0.0]) && near(v.axes[1], [1.0, 0.0, 0.0]), "{v:?}");
        let (f, l) = screen_rows(v.axes[1], v.axes[2]);
        assert!(near(f, [1.0, 0.0, 0.0]) && near(l, [0.0, 0.0, -1.0]), "{f:?} {l:?}");
        // Side: level with the hero's middle, looking the way its yaw faces.
        let side = Mode { camera: Some(ModeCamera::Side), distance: 10.0, place: Place { turn: [90.0, 0.0, 0.0], ..base.place }, ..base.clone() };
        let v = side.camera_view([0.0; 3], 0.0).unwrap();
        assert!(near(v.eye, [-10.0, MODE_LOOK_UP, 0.0]) && near(v.axes[2], [1.0, 0.0, 0.0]), "{v:?}");
        // Follow: behind the way given (yaw 180: the hero faces -z), its pitch above him.
        let follow = Mode { camera: Some(ModeCamera::Follow), distance: 10.0, place: Place { turn: [0.0, 30.0, 0.0], ..base.place }, ..base.clone() };
        let v = follow.camera_view([0.0; 3], 180.0).unwrap();
        assert!(near(v.eye, [0.0, MODE_LOOK_UP + 5.0, 8.660254]) && near(v.axes[2], [0.0, -0.5, -0.8660254]), "{v:?}");
        let (f, _) = screen_rows(v.axes[1], v.axes[2]);
        assert!(near(f, [0.0, 0.0, -1.0]), "{f:?}");
        // The controls.
        use crate::hero::HeroInput;
        let all = HeroInput { side: 0.5, forward: -1.0, run: true, jump: true, attack_held: true, attack: true, square: true, square_held: true, guard: true, r2_held: true, circle_held: true, cross_held: true, l2: true };
        assert_eq!(mode_input(&all, None, false), all);
        assert_eq!(mode_input(&all, Some(ModeControls::Move), false), HeroInput { side: 0.5, forward: -1.0, ..HeroInput::default() });
        assert_eq!(mode_input(&all, Some(ModeControls::Aim), false), HeroInput { attack: true, attack_held: true, circle_held: true, r2_held: true, ..HeroInput::default() });
        assert_eq!(mode_input(&all, Some(ModeControls::Still), false), HeroInput::default());
        let held = mode_input(&all, None, true);
        assert_eq!((held.side, held.forward, held.jump, held.run, held.attack), (0.0, 0.0, false, false, true));
        // Aim: the stick's way on the screen, none for a small push.
        let rows = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        assert_eq!(aim_way(0.0, 1.0, rows), Some([0.0, 0.0, 1.0]));
        assert_eq!(aim_way(1.0, 0.0, rows), Some([1.0, 0.0, 0.0]));
        assert_eq!(aim_way(0.1, 0.1, rows), None);
    }

    #[test]
    fn every_player_walks_into_and_out_of_areas() {
        let events = events_of("neo-rs level 1\nevent 1 box at 0 0 0 size 4 3 4 do flag 5 on\nevent 2 leave box at 20 0 0 size 4 3 4 do flag 6 on\nevent 3 box at 40 0 0 size 4 3 4 once do flag 7 on\n");
        let all = || events.iter().map(|(id, e)| (*id, e));
        let ok = |_: u32, _: &Event| true;
        let (out, a, b, c) = ([0.0, 0.0, 60.0], [0.0, 0.5, 0.0], [20.0, 0.5, 0.0], [40.0, 0.5, 0.0]);
        let mut run = EventRun::default();
        // Player 2 starts inside the leave area: it stands there, it didn't walk in.
        assert!(run.step_players(all(), &[out, b], &[], ok).is_empty());
        // Player 2 walks out of the leave area into the area: both run, set off by player 2.
        assert_eq!(run.step_players(all(), &[out, a], &[], ok), vec![(1, 1), (2, 1)]);
        assert!(run.step_players(all(), &[out, a], &[], ok).is_empty(), "not again while it stays in");
        // Player 1 walks in while player 2 is in: each player's walk counts.
        assert_eq!(run.step_players(all(), &[a, a], &[], ok), vec![(1, 0)]);
        // Player 2 walks out of the area it stood in from the start: the leave event runs for it.
        let mut run2 = EventRun::default();
        assert!(run2.step_players(all(), &[out, b], &[], ok).is_empty());
        assert_eq!(run2.step_players(all(), &[out, out], &[], ok), vec![(2, 1)]);
        // A player who comes into the game standing in an area arrived there: it doesn't run.
        let mut run3 = EventRun::default();
        assert!(run3.step_players(all(), &[out], &[], ok).is_empty());
        assert!(run3.step_players(all(), &[out, a], &[], ok).is_empty(), "player 2 came into the game in it");
        assert!(run3.step_players(all(), &[out, a, a], &[], ok).is_empty(), "player 3 came into the game in it");
        // A player put down in an area (brought back beside player 1) arrived there too.
        run3.arrived_player(1, all(), c);
        assert!(run3.step_players(all(), &[out, c, a], &[], ok).is_empty());
        // Once a visit: a second player walking in later doesn't run it again.
        assert_eq!(run3.step_players(all(), &[c, c, a], &[], ok), vec![(3, 0)]);
        assert!(run3.step_players(all(), &[c, out, c], &[], ok).is_empty());
        // Players who leave the game take their places with them; one player alone is as before.
        assert!(run3.step_players(all(), &[out], &[], ok).is_empty());
        assert_eq!(run3.step(all(), a, &[], ok), vec![1]);
        // Tests that don't hold keep a player "not in", so it runs once they hold.
        let mut run4 = EventRun::default();
        let _ = run4.step_players(all(), &[out, out], &[], ok);
        assert!(run4.step_players(all(), &[out, a], &[], |_, _| false).is_empty());
        assert_eq!(run4.step_players(all(), &[out, a], &[], ok), vec![(1, 1)]);
    }

    #[test]
    fn level_files_go_as_bytes_and_come_back() {
        let mut f = LevelFiles::default();
        f.files.insert(91000, ("neo-rs level 1\nlevel \"Camp\"\n".into(), Some(vec![1, 2, 3])));
        f.files.insert(909, ("neo-rs level 1\nadd 1 item 98 at 0 0 0\n".into(), None));
        let b = f.to_bytes();
        assert_eq!(LevelFiles::from_bytes(&b), Ok(f.clone()));
        assert_eq!(LevelFiles::from_bytes(&LevelFiles::default().to_bytes()), Ok(LevelFiles::default()));
        assert_ne!(LevelFiles::hash_of(&b), LevelFiles::hash_of(&LevelFiles::default().to_bytes()));
        // Short, damaged or padded bytes are refused, never read wrong.
        for k in 0..b.len() {
            assert!(LevelFiles::from_bytes(&b[..k]).is_err(), "{k} bytes");
        }
        let mut long = b.clone();
        long.push(0);
        assert!(LevelFiles::from_bytes(&long).is_err());
        let mut many = b.clone();
        many[4..8].copy_from_slice(&(LEVEL_FILES_MOST as u32 + 1).to_le_bytes());
        assert!(LevelFiles::from_bytes(&many).is_err());
        let mut bad = b.clone();
        bad[0] = b'X';
        assert!(LevelFiles::from_bytes(&bad).is_err());
        // A world twice.
        let mut twice = LEVEL_FILES_MAGIC.to_vec();
        twice.extend_from_slice(&2u32.to_le_bytes());
        for _ in 0..2 {
            twice.extend_from_slice(&5u32.to_le_bytes());
            twice.extend_from_slice(&0u32.to_le_bytes());
            twice.extend_from_slice(&u32::MAX.to_le_bytes());
        }
        assert!(LevelFiles::from_bytes(&twice).unwrap_err().contains("twice"));
    }

    #[test]
    fn a_joiner_applies_what_everyone_sees() {
        let a = |t: &str| action_from_text(t).unwrap();
        for t in ["show 3", "hide 3", "move 3 4 2 wait", "animate 3 play", "mover 3 start wait", "effect 3 stop", "hazard 3 off", "set apples 2", "add apples 1", "quest \"Apples\" \"Find them\"", "done \"Apples\"", "counter apples \"Apples\" of 3", "clock down 30"] {
            assert!(joiner_applies(&a(t)), "{t}");
        }
        for t in ["warp 909 0", "go 91001 2", "text \"hi\"", "flag 5 on", "give 98 1", "money 5", "heal", "camera 3", "animate object 3 play", "spawn 3", "wait 1"] {
            assert!(!joiner_applies(&a(t)), "{t}");
        }
        assert_eq!(joiner_form(&a("move 3 4 2 wait")), a("move 3 4 2"));
        assert_eq!(joiner_form(&a("mover 3 start wait")), a("mover 3 start"));
        // A later joiner gets the last of each key; quest values go with the progress.
        assert_eq!(joiner_key(&a("show 3")), joiner_key(&a("hide 3")));
        assert_ne!(joiner_key(&a("show 3")), joiner_key(&a("show 4")));
        assert_eq!(joiner_key(&a("set apples 2")), None);
        // Who sets off what.
        assert!(each_player(&Trigger::Area) && each_player(&Trigger::Leave) && each_player(&Trigger::Talk(1)) && each_player(&Trigger::Hit));
        assert!(!each_player(&Trigger::Pickup(1)) && !each_player(&Trigger::Enter) && !each_player(&Trigger::Bought(None)) && !each_player(&Trigger::Died { spare: false }) && !each_player(&Trigger::Locked(1)));
    }

    #[test]
    fn the_players_test_reads_writes_and_checks() {
        let text = "neo-rs level 1\nevent 1 box at 0 0 0 size 4 3 4 if players >= 2 do show 2\nevent 3 enter if players > 4 do heal\n";
        let events = events_of(text);
        assert_eq!(events[0].1.tests, vec![Test::Players { op: Op::Ge, n: 2 }]);
        assert_eq!(test_text(&events[0].1.tests[0]), "players >= 2");
        let (e, _) = Edits::parse(text);
        assert!(e.write().contains("if players >= 2 do"), "{}", e.write());
        let (_, problems) = check(text, 91000, true);
        assert!(problems.iter().any(|p| !p.error && p.message.contains("event 3 tests players > 4, which never holds")), "{problems:?}");
        assert!(!problems.iter().any(|p| p.message.contains("event 1 tests players")), "{problems:?}");
        assert!(Edits::parse("neo-rs level 1\nevent 1 enter if players many do heal\n").1.len() == 1);
    }
}

/// Part 88 (score and lives; this build's own, for minigames).
#[cfg(test)]
mod score_tests {
    use super::*;

    fn events_of(text: &str) -> Vec<(u32, Event)> {
        let (e, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        e.pieces.iter().filter_map(|(&id, p)| if let Piece::Event(ev) = p { Some((id, ev.clone())) } else { None }).collect()
    }

    const LEVEL: &str = "neo-rs level 1
start at 0 0 0
add 1 item 12 at 0 0 5
add 2 item 12 at 5 0 5
add 3 item 12 at -5 0 5
list 4 1 2 3 at 0 1 0
mode 5 camera above 20 controls move lives lives hit at 0 0 0
event 6 enter once do set snaps 0; set lives 3; counter snaps \"Snaps\" score; counter lives \"Lives\" lives; counter left \"Left\" of 5; random gap 1 6; pick 4; show 4; mode 5 on
event 7 button jump mode 5 do add snaps 1; choose; add snaps 1; or; add snaps 2; or; hide 4; end
event 8 out lives do mode 5 off; best snaps
event 9 when if best snaps beaten and best snaps >= 3 and near 4 2 do text \"New best\"
";

    /// The new words read, written back as they were read, and checked with no problem.
    #[test]
    fn score_and_lives_read_write_and_check() {
        let (edits, errors) = Edits::parse(LEVEL);
        assert!(errors.is_empty(), "{errors:?}");
        let ev = |id| match edits.pieces.get(&id) {
            Some(Piece::Event(e)) => e.clone(),
            p => panic!("{p:?}"),
        };
        let Some(Piece::Mode(m)) = edits.pieces.get(&5) else { panic!() };
        assert_eq!((m.lives.as_deref(), m.lives_hit), (Some("lives"), true));
        let Some(Piece::List(l)) = edits.pieces.get(&4) else { panic!() };
        assert_eq!((l.members.clone(), l.place.at), (vec![1, 2, 3], [0.0, 1.0, 0.0]));
        let six = ev(6).actions;
        assert_eq!(six[2], Action::Counter { name: "snaps".into(), label: Some("Snaps".into()), of: None, shown: Shown::Score });
        assert_eq!(six[3], Action::Counter { name: "lives".into(), label: Some("Lives".into()), of: None, shown: Shown::Lives });
        assert_eq!(six[4], Action::Counter { name: "left".into(), label: Some("Left".into()), of: Some(5), shown: Shown::List });
        assert_eq!((six[5].clone(), six[6].clone()), (Action::Random { name: "gap".into(), lo: 1, hi: 6 }, Action::Pick(4)));
        assert_eq!(ev(7).actions[1..].to_vec(), vec![Action::Choose, Action::Add { name: "snaps".into(), n: 1 }, Action::Or, Action::Add { name: "snaps".into(), n: 2 }, Action::Or, Action::Hide(4), Action::End]);
        assert_eq!((ev(8).trigger, ev(8).actions[1].clone()), (Trigger::Out("lives".into()), Action::Best("snaps".into())));
        let tests = ev(9).tests;
        assert_eq!(tests[..2].to_vec(), vec![Test::Best { name: "snaps".into(), than: None }, Test::Best { name: "snaps".into(), than: Some((Op::Ge, 3)) }]);
        let w = edits.write();
        for line in [
            "list 4 1 2 3 at 0 1 0\n",
            "mode 5 camera above 20 controls move lives lives hit\n",
            "counter snaps \"Snaps\" score; counter lives \"Lives\" lives; counter left \"Left\" of 5; random gap 1 6; pick 4",
            "choose; add snaps 1; or; add snaps 2; or; hide 4; end\n",
            "event 8 out lives do mode 5 off; best snaps\n",
            "best snaps beaten and best snaps >= 3",
        ] {
            assert!(w.contains(line), "{line:?} not in\n{w}");
        }
        assert_eq!(Edits::parse(&w).0.pieces, edits.pieces);
        // The Inspector's settings: a mode's lives, a list's pieces.
        assert_eq!(look_settings(&Piece::Mode(m.clone())).as_deref(), Some("camera above 20 controls move lives lives hit"));
        assert_eq!(look_settings(&Piece::List(l.clone())).as_deref(), Some("1 2 3"));
        assert_eq!(with_look_settings(&Piece::List(l.clone()), "3 1").unwrap(), Piece::List(PieceList { place: l.place, members: vec![3, 1] }));
        assert!(with_look_settings(&Piece::List(l.clone()), "").is_err());
        assert_eq!(piece_word(&Piece::List(l.clone())), "list");
        // A list stands for its items where an item is wanted (show, near): no problem.
        let (_, problems) = check(LEVEL, 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
        // The values they use.
        let uses = edits.uses();
        assert!(uses.values["gap"].contains(&"event 6 sets it at random".to_string()) && uses.values["snaps"].contains(&"event 8 keeps its best".to_string()), "{uses:?}");
    }

    /// What check says of a list, a pick, a choose, lives and bests that won't work.
    #[test]
    fn score_and_lives_problems() {
        let text = "neo-rs level 1
point 1 at 0 0 0
add 2 item 12 at 0 0 5
list 3 2 99
list 4 3
list 5 2 1
mode 6 lives hearts at 0 0 0
event 7 enter do pick 1; show 5; choose; heal; end; best score
event 8 pickup 4 do or
event 9 when if best other > 1 do heal
event 10 out coins do heal
list 11 2
event 12 enter do mode 6 on
";
        let (_, problems) = check(text, 91000, true);
        let said = |p: &str, error: bool| problems.iter().any(|q| q.message.contains(p) && q.error == error);
        assert!(said("list 3 names 99, but there is no piece 99", true), "{problems:?}");
        assert!(said("list 4 names list 3 (a list's pieces aren't lists)", true), "{problems:?}");
        assert!(said("event 7 picks from 1, but piece 1 is a point (pick names a list line)", true), "{problems:?}");
        assert!(said("event 7 shows or hides 5, but piece 5 is a list", true), "a list of an item and a point isn't shown: {problems:?}");
        assert!(said("event 7's choose has one part", false), "{problems:?}");
        assert!(said("event 7 keeps the best of value score, which no event sets", false), "{problems:?}");
        assert!(said("event 8 has an or that isn't in a choose", true), "{problems:?}");
        assert!(said("event 8 names list 4, but only actions and tests follow a list's pick", true), "{problems:?}");
        assert!(said("event 9 tests the best of value other, but no event keeps it", false), "{problems:?}");
        assert!(said("event 10 waits for value coins to run out, but no event sets it", false), "{problems:?}");
        assert!(said("mode 6's lives (hearts) run out with nothing to say so", false), "{problems:?}");
        assert!(said("list 11 is never named by an action or test", false), "{problems:?}");
        for bad in ["list 1 at 0 0 0", "list 1 a b", "event 1 enter do random x 5 1", "event 1 enter do random 5 1 2", "event 1 enter do pick", "event 1 enter if best x do heal", "event 1 out do heal", "mode 1 lives at 0 0 0", "event 1 enter do counter x \"X\" scored"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad}");
        }
        let many = format!("neo-rs level 1\nlist 1{}\n", " 2".repeat(LIST_MOST + 1));
        assert!(!Edits::parse(&many).1.is_empty());
    }

    /// A choose's parts: split at its own ors (a block inside passed over), one put in its place; a stray or dropped.
    #[test]
    fn choose_runs_one_part() {
        let actions = events_of("neo-rs level 1\nevent 1 enter do choose; add a 1; or; if value a > 0; add b 1; or; add c 1; end; or; add d 1; end; add e 1\n").remove(0).1.actions;
        let a = |n: &str| Action::Add { name: n.into(), n: 1 };
        for (k, want) in [(0, vec![a("a"), a("e")]), (1, vec![Action::If(vec![Test::Value { name: "a".into(), op: Op::Gt, n: 0 }]), a("b"), a("c"), Action::End, a("e")]), (2, vec![a("d"), a("e")])] {
            let mut q: std::collections::VecDeque<Action> = closed(&actions).into();
            assert_eq!(q.pop_front(), Some(Action::Choose));
            let mut asked = 0;
            assert_eq!(choose(&mut q, |n| {
                asked = n;
                k
            }), 3);
            assert_eq!((asked, q.into_iter().collect::<Vec<_>>()), (3, want), "part {k}");
        }
        // An or outside a choose (inside the if) is dropped; the if's stays.
        let actions = events_of("neo-rs level 1\nevent 1 enter do or; if value a > 0; or; end; choose; or; end\n").remove(0).1.actions;
        assert_eq!(closed(&actions), vec![Action::If(vec![Test::Value { name: "a".into(), op: Op::Gt, n: 0 }]), Action::End, Action::Choose, Action::Or, Action::End]);
        // (The or inside the if above isn't the choose's: it is dropped, so the if holds both adds.)
        // A choose with no end runs to the actions' end; a pick past the parts takes the last.
        let mut q: std::collections::VecDeque<Action> = vec![Action::Heal, Action::Or, Action::Kill].into();
        assert_eq!(choose(&mut q, |_| 7), 2);
        assert_eq!(q, vec![Action::Kill]);
    }

    /// An out event runs when its value runs out, by name; lives as a mode keeps them.
    #[test]
    fn out_events_run_when_values_run_out() {
        let events = events_of("neo-rs level 1\nevent 1 out lives do heal\nevent 2 out time once do heal\n");
        let all = || events.iter().map(|(id, e)| (*id, e));
        let mut run = EventRun::default();
        let mut step = |h: &[Happening]| run.step(all(), [0.0; 3], h, |_, _| true);
        assert!(step(&[]).is_empty());
        assert_eq!(step(&[Happening::Out("lives".into())]), vec![1]);
        assert_eq!(step(&[Happening::Out("time".into()), Happening::Out("lives".into())]), vec![1, 2]);
        assert_eq!(step(&[Happening::Out("time".into())]), Vec::<u32>::new(), "once a visit");
    }

    /// The AI guide's section on score and lives, after "Buttons and modes" and before "The world", with every word
    /// they read and the phase's note, and its example level reading with no problem.
    #[test]
    fn the_ai_guide_has_score_and_lives() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let at = guide.find("### Score and lives").expect("the section");
        assert!(guide.find("### Buttons and modes").unwrap() < at && at < guide.find("## The world").unwrap());
        let section = &guide[at..guide.find("## The world").unwrap()];
        for w in ["counter NAME \"LABEL\" score", "counter NAME \"LABEL\" lives", "lives NAME [hit]", "out NAME", "best NAME", "best NAME OP N", "best NAME beaten", "random NAME MIN MAX", "choose", "or", "end", "list ID PIECE", "pick ID", "score", "test watch"] {
            assert!(section.contains(&format!("`{w}")), "the section has no `{w}");
        }
        assert!(section.contains("All of this phase is this build's own"));
        let example = section.split("```").nth(1).expect("its example");
        let (_, problems) = check(&format!("neo-rs level 1
start at 0 0 0
{}", example.trim()), 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
    }

    /// Part 91: a mode's score and prizes read and written back, the prizes a score wins by their least scores, the
    /// win and lose actions, and what check says of them.
    #[test]
    fn mode_ends_and_prizes() {
        let text = "neo-rs level 1
start at 0 0 0
mode 2 controls none lives lives score snaps prize 3 money 50 prize 5 item 57 2 prize 8 flag 900 prize -1 item 12 at 0 0 0
event 3 enter do set snaps 0; set lives 3; mode 2 on
event 4 button jump mode 2 do add snaps 1
event 5 out lives do mode 2 lose
event 6 when if value snaps >= 10 do mode 2 win
";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let Some(Piece::Mode(m)) = edits.pieces.get(&2) else { panic!() };
        assert_eq!(m.score.as_deref(), Some("snaps"));
        assert_eq!(m.prizes, vec![(3, Prize::Money(50)), (5, Prize::Item { id: 57, n: 2 }), (8, Prize::Flag(900)), (-1, Prize::Item { id: 12, n: 1 })]);
        assert_eq!(m.settings(), "controls none lives lives score snaps prize 3 money 50 prize 5 item 57 2 prize 8 flag 900 prize -1 item 12 1");
        // The thresholds: each prize whose least the score reaches, in the line's order.
        assert!(m.prizes_for(-2).is_empty());
        assert_eq!(m.prizes_for(0), vec![Prize::Item { id: 12, n: 1 }]);
        assert_eq!(m.prizes_for(3), vec![Prize::Money(50), Prize::Item { id: 12, n: 1 }]);
        assert_eq!(m.prizes_for(7), vec![Prize::Money(50), Prize::Item { id: 57, n: 2 }, Prize::Item { id: 12, n: 1 }]);
        assert_eq!(m.prizes_for(8).len(), 4);
        assert_eq!(m.prizes_for(i32::MAX).len(), 4);
        let ev = |id| match edits.pieces.get(&id) {
            Some(Piece::Event(e)) => e.clone(),
            p => panic!("{p:?}"),
        };
        assert_eq!((ev(5).actions, ev(6).actions), (vec![Action::Finish { id: 2, won: false }], vec![Action::Finish { id: 2, won: true }]));
        let w = edits.write();
        assert!(w.contains("event 5 out lives do mode 2 lose\n") && w.contains("do mode 2 win\n"), "{w}");
        assert_eq!(Edits::parse(&w).0.pieces, edits.pieces);
        assert_eq!(look_settings(&Piece::Mode(m.clone())).as_deref(), Some(m.settings().as_str()));
        let (_, problems) = check(text, 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
        // Words that won't read.
        for bad in ["mode 2 score at 0 0 0", "mode 2 prize money 5 at 0 0 0", "mode 2 prize 5 gold 3 at 0 0 0", "mode 2 prize 5 money 0 at 0 0 0"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\n{bad}\n")).1.is_empty(), "{bad} read");
        }
        let many = (0..=MODE_PRIZES_MOST).map(|k| format!(" prize {k} money 1")).collect::<String>();
        assert!(!Edits::parse(&format!("neo-rs level 1\nmode 2{many} at 0 0 0\n")).1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nevent 1 enter do mode 2 won\n").1.is_empty());
        // What check says: an end of a piece that isn't a mode, prizes with no score, a score never set, and a score
        // with nothing ending the mode.
        let says = |text: &str| check(&format!("neo-rs level 1\nstart at 0 0 0\npoint 9 at 0 0 0\n{text}"), 91000, true).1.iter().map(|p| p.message.clone()).collect::<Vec<_>>();
        let p = says("mode 2 controls none prize 3 money 5 at 0 0 0\nevent 3 enter do mode 2 on; mode 9 win\nevent 4 enter do mode 2 lose");
        assert!(p.iter().any(|t| t.contains("ends mode 9 won or lost, but")) && p.iter().any(|t| t.contains("mode 2 has prizes but no score")), "{p:?}");
        let p = says("mode 2 controls none score pts at 0 0 0\nevent 3 enter do mode 2 on; mode 2 win");
        assert!(p.iter().any(|t| t.contains("mode 2's score (pts) is never set")), "{p:?}");
        let p = says("mode 2 score pts at 0 0 0\nevent 3 enter do set pts 0; mode 2 on");
        assert!(p.iter().any(|t| t.contains("mode 2 has a score or prizes, but nothing ends it")) && !p.iter().any(|t| t.contains("takes nothing over")), "{p:?}");
    }

    /// The AI guide's section on winning and losing, after "Score and lives" and before "The world", with the words
    /// it adds, the sounds named, the request for the original's look, and its example level reading with no problem.
    #[test]
    fn the_ai_guide_has_winning_and_losing() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let at = guide.find("### Winning and losing").expect("the section");
        assert!(guide.find("### Score and lives").unwrap() < at && at < guide.find("## The world").unwrap());
        let section = &guide[at..guide.find("## The world").unwrap()];
        for w in ["score NAME", "prize LEAST PRIZE", "money N", "item ITEM [N]", "flag N", "mode ID win", "mode ID lose", "end", "save N", "load N", "pad CIRCLE", "pad TRIANGLE"] {
            assert!(section.contains(&format!("`{w}")), "the section has no `{w}");
        }
        for w in ["this build's own", "R-0364", "stinger 7", "stinger 3", "Retry", "Done"] {
            assert!(section.contains(w), "the section doesn't say {w}");
        }
        let example = section.split("```").nth(1).expect("its example");
        let (_, problems) = check(&format!("neo-rs level 1\nstart at 0 0 0\n{}", example.trim()), 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
    }

    /// Bests: kept by world and name when above (or the first), saved with the slot and read back.
    #[test]
    fn bests_kept_and_saved() {
        let mut p = Progress::default();
        assert!(p.is_empty() && p.best_of(91000, "snaps").is_none());
        assert!(p.keep_best(91000, "snaps", 0), "the first is kept, even 0");
        assert!(p.keep_best(91000, "snaps", 5));
        assert!(!p.keep_best(91000, "snaps", 5) && !p.keep_best(91000, "snaps", 2), "not above it");
        assert!(p.keep_best(91001, "snaps", 1) && p.keep_best(91000, "laps", -3));
        assert_eq!((p.best_of(91000, "snaps"), p.best_of(91001, "snaps"), p.best_of(91000, "laps")), (Some(5), Some(1), Some(-3)));
        assert!(!p.is_empty());
        let text = Progress::write_slots(&[(7, p.clone())]);
        assert!(text.contains("best 91000 snaps 5\n") && text.contains("best 91000 laps -3\n") && text.contains("best 91001 snaps 1\n"), "{text}");
        let (slots, errors) = Progress::parse_slots(&text);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(slots, vec![(7, p)]);
        assert!(!Progress::parse_slots("neo-rs progress 1\nslot 1\nbest 91000 9x 1\n").1.is_empty());
    }
}

#[cfg(test)]
mod spawn_tests {
    use super::*;

    /// Part 89's words: a spawn of a copy with any of its parts in any order (written back in one order), a bare
    /// spawn still a spawner's, despawn, the gone trigger and the spawned test; each reads back as it was written.
    #[test]
    fn spawns_read_and_written() {
        let text = "neo-rs level 1\nstart at 0 0 0\nadd 3 model 120 0 at 0 -50 0\npoint 7 at 0 0 5\npoint 8 at 5 0 5\npath 9 dirt width 2 points 0 0 0 4 0 0\nlist 10 3\n\
event 1 enter do spawn 3 for 5 at 1 12 2 fall; spawn 3 bounce speed 6 at hero as 10; spawn 3 at 7 follow 7 8; spawn 3 chase for 2.5; spawn 3 flee speed 8; spawn 3 follow 9\n\
event 2 gone 3 if spawned 3 >= 2 and spawned all < 64 do despawn 3; despawn all; despawn 3000000000; spawn 3; spawn 3 off\n";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let ev = |id: u32| match &edits.pieces[&id] {
            Piece::Event(e) => e.clone(),
            _ => unreachable!(),
        };
        let a = ev(1).actions;
        let copy = |id, at, seconds, list, moves| Action::SpawnCopy(SpawnCopy { id, at, seconds, list, moves });
        let mv = |rule: MoveRule, speed: f32| Some(Moves { rule, speed });
        assert_eq!(a[0], copy(3, Some(SpawnAt::Place([1.0, 12.0, 2.0])), Some(5.0), None, mv(MoveRule::Fall, 15.0)));
        assert_eq!(a[1], copy(3, Some(SpawnAt::Hero), None, Some(10), mv(MoveRule::Bounce, 6.0)));
        assert_eq!(a[2], copy(3, Some(SpawnAt::Piece(7)), None, None, mv(MoveRule::Follow(vec![7, 8]), 3.0)));
        assert_eq!(a[3], copy(3, None, Some(2.5), None, mv(MoveRule::Chase, 4.0)));
        assert_eq!(a[4], copy(3, None, None, None, mv(MoveRule::Flee, 8.0)));
        assert_eq!(a[5], copy(3, None, None, None, mv(MoveRule::Follow(vec![9]), 3.0)));
        let e2 = ev(2);
        assert_eq!(e2.trigger, Trigger::Gone(3));
        assert_eq!(e2.tests, vec![Test::Spawned { id: Some(3), op: Op::Ge, n: 2 }, Test::Spawned { id: None, op: Op::Lt, n: 64 }]);
        assert_eq!(e2.actions, vec![Action::Despawn(Some(3)), Action::Despawn(None), Action::Despawn(Some(3_000_000_000)), Action::Spawn { id: 3, on: true }, Action::Spawn { id: 3, on: false }]);
        // Written in one order, and read back the same.
        let written = action_text(&a[0]);
        assert_eq!(written, "spawn 3 at 1 12 2 for 5 fall");
        assert_eq!(action_text(&a[1]), "spawn 3 at hero as 10 bounce speed 6");
        assert_eq!(action_text(&a[2]), "spawn 3 at 7 follow 7 8");
        assert_eq!((trigger_text(&e2.trigger), test_text(&e2.tests[1])), ("gone 3".to_string(), "spawned all < 64".to_string()));
        let back = edits.write();
        assert_eq!(Edits::parse(&back).0.pieces, edits.pieces, "{back}");
        // Words that won't read.
        for bad in [
            "spawn 3 for 0",
            "spawn 3 for 601",
            "spawn 3 speed 5",
            "spawn 3 fall speed 0",
            "spawn 3 fall bounce",
            "spawn 3 for 2 for 3",
            "spawn 3 at 1 2",
            "spawn 3 at x",
            "spawn 3 follow",
            "spawn 3 as",
            "despawn",
            "despawn some",
            "spawn 3 for 2 off",
        ] {
            assert!(!Edits::parse(&format!("neo-rs level 1\nevent 1 enter do {bad}\n")).1.is_empty(), "{bad} read");
        }
        assert!(!Edits::parse("neo-rs level 1\nevent 1 enter if spawned >= 1 do wait 1\n").1.is_empty());
        assert!(!Edits::parse("neo-rs level 1\nevent 1 gone do wait 1\n").1.is_empty());
    }

    /// What check says of spawns: a piece that can't be copied, a bad place, list or way, a gone with no timed spawn,
    /// and a piece whose id is in the copies' ids.
    #[test]
    fn spawns_checked() {
        let says = |text: &str| {
            check(&format!("neo-rs level 1\nstart at 0 0 0\nadd 3 model 120 0 at 0 -50 0\npoint 7 at 0 0 5\npath 9 dirt width 2 points 0 0 0 4 0 0\nlist 10 3\nspawner 11 character 1101 2 at 0 0 0\n{text}"), 91000, true)
                .1
                .iter()
                .map(|p| p.message.clone())
                .collect::<Vec<_>>()
        };
        let p = says("event 1 enter do spawn 3 for 5 fall as 10; spawn 3 at 7 follow 9; spawn 10 chase; spawn 3; spawn 11; despawn 3; despawn all\nevent 2 gone 3 if spawned 3 > 0 do despawn 3");
        assert!(p.is_empty(), "{p:?}");
        let p = says("event 1 enter do spawn 7 for 5; spawn 3 at 9; spawn 3 as 7; spawn 3 follow 7 9; spawn 9; spawn 3 off; despawn 7\nevent 2 gone 7 if spawned 9 > 0 do wait 1\nevent 4 gone 3 do wait 1");
        for want in [
            "spawns a copy of 7, but",
            "spawns a thing at 9, but",
            "puts what it spawns in list 7, but",
            "spawn follows",
            "starts spawner 9 or spawns a copy of it",
            "stops spawner 3, but",
            "takes away the copies of 7",
            "waits for a copy of 7 to go, but",
            "counts the copies of 9",
            "no spawn of 3 gives it a time",
        ] {
            assert!(p.iter().any(|t| t.contains(want)), "no \"{want}\": {p:?}");
        }
        let p = says("point 3000000001 at 0 0 0");
        assert!(p.iter().any(|t| t.contains("in the spawned things' ids")), "{p:?}");
        // A gone trigger names a piece itself, not a list's pick.
        let p = says("event 1 enter do spawn 10 for 2\nevent 2 gone 10 do wait 1");
        assert!(p.iter().any(|t| t.contains("names list 10")), "{p:?}");
    }

    /// The AI guide's section on things that come and go, after "Winning and losing" and before "The world", with the
    /// words it adds and its example level reading with no problem.
    #[test]
    fn the_ai_guide_has_things_that_come_and_go() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let at = guide.find("### Things that come and go").expect("the section");
        assert!(guide.find("### Winning and losing").unwrap() < at && at < guide.find("## The world").unwrap());
        let section = &guide[at..guide.find("## The world").unwrap()];
        for w in ["spawn ID [at X Y Z|at PIECE|at hero]", "for SECONDS", "as LIST", "fall", "bounce", "chase", "flee", "follow WAY", "despawn ID|all", "gone ID", "spawned ID OP N", "spawned", "at hero"] {
            assert!(section.contains(&format!("`{w}")), "the section has no `{w}");
        }
        for w in ["all of this phase it is this build's own", "3000000000", "64", "not built"] {
            assert!(section.contains(w), "the section doesn't say {w}");
        }
        let example = section.split("```").nth(1).expect("its example");
        let (_, problems) = check(&format!("neo-rs level 1\nstart at 0 0 0\n{}", example.trim()), 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
    }
}

#[cfg(test)]
mod touch_tests {
    use super::*;

    /// Part 90's words: the touch trigger (the hero or a piece each side, within), the hit trigger on a piece (times),
    /// the hits test; an area's hit still the area's; each reads back as it was written.
    #[test]
    fn hits_and_touches_read_and_written() {
        let text = "neo-rs level 1\nstart at 0 0 0\nadd 3 model 120 0 at 0 0 5\nadd 4 item 50 at 3 0 5\npoint 7 at 0 0 9\nlist 10 3 4\n\
event 21 touch hero 3 do hide 3\nevent 22 touch 3 4 within 1.5 do wait 1\nevent 23 touch 10 hero do wait 1\nevent 24 hit 3 do wait 1\n\
event 25 hit 10 times 3 if hits 3 >= 2 do wait 1\nevent 26 hit box at 0 1 5 size 1 2 1 do wait 1\n";
        let (edits, errors) = Edits::parse(text);
        assert!(errors.is_empty(), "{errors:?}");
        let ev = |id: u32| match &edits.pieces[&id] {
            Piece::Event(e) => e.clone(),
            _ => unreachable!(),
        };
        assert_eq!(ev(21).trigger, Trigger::Touch { a: Toucher::Hero, b: Toucher::Piece(3), within_cm: None });
        assert_eq!(ev(22).trigger, Trigger::Touch { a: Toucher::Piece(3), b: Toucher::Piece(4), within_cm: Some(150) });
        assert_eq!(ev(23).trigger, Trigger::Touch { a: Toucher::Piece(10), b: Toucher::Hero, within_cm: None });
        assert_eq!(ev(24).trigger, Trigger::HitPiece { id: 3, times: 1 });
        assert_eq!(ev(25).trigger, Trigger::HitPiece { id: 10, times: 3 });
        assert_eq!(ev(25).tests, vec![Test::Hits { id: 3, op: Op::Ge, n: 2 }]);
        assert_eq!(ev(26).trigger, Trigger::Hit);
        let words: Vec<String> = (21..=25).map(|k| trigger_text(&ev(k).trigger)).collect();
        assert_eq!(words, ["touch hero 3", "touch 3 4 within 1.5", "touch 10 hero", "hit 3", "hit 10 times 3"]);
        assert_eq!(test_text(&ev(25).tests[0]), "hits 3 >= 2");
        let back = edits.write();
        assert_eq!(Edits::parse(&back).0.pieces, edits.pieces, "{back}");
        // The editor's typed words after the trigger's word.
        assert_eq!(touch_trigger("hero 30 within 1"), Ok(Trigger::Touch { a: Toucher::Hero, b: Toucher::Piece(30), within_cm: Some(100) }));
        assert_eq!(hit_piece_trigger("20 times 3"), Ok(Trigger::HitPiece { id: 20, times: 3 }));
        assert!(touch_trigger("hero hero").is_err() && touch_trigger("hero").is_err() && hit_piece_trigger("20 times").is_err() && hit_piece_trigger("20 3").is_err());
        // Words that won't read.
        for bad in ["touch hero hero", "touch 3", "touch 3 4 within 51", "touch 3 4 within", "touch 3 x", "hit 3 times 0", "hit 3 times 1001", "hit 3 times"] {
            assert!(!Edits::parse(&format!("neo-rs level 1\nevent 21 {bad} do wait 1\n")).1.is_empty(), "{bad} read");
        }
        assert!(!Edits::parse("neo-rs level 1\nevent 21 enter if hits >= 1 do wait 1\n").1.is_empty());
    }

    /// What check says of hits and touches: a touch and a hit may name a list; a touch takes a point, a hit doesn't;
    /// a piece that has no place in play is an error.
    #[test]
    fn hits_and_touches_checked() {
        let says = |text: &str| {
            check(&format!("neo-rs level 1\nstart at 0 0 0\nadd 3 model 120 0 at 0 0 5\nadd 4 item 50 at 3 0 5\npoint 7 at 0 0 9\nlist 10 3 4\nspawner 11 character 1101 2 at 0 0 0\n{text}"), 91000, true)
                .1
                .iter()
                .map(|p| p.message.clone())
                .collect::<Vec<_>>()
        };
        let p = says("event 21 touch hero 10 do despawn 10\nevent 22 hit 10 times 2 if hits 3 > 0 do wait 1\nevent 23 touch 7 3 within 2 do wait 1\nevent 25 hit 4 do hide 4");
        assert!(p.is_empty(), "{p:?}");
        let p = says("event 21 touch hero 11 do wait 1\nevent 22 hit 7 do wait 1\nevent 23 enter if hits 7 > 0 do wait 1\nevent 24 touch 12 3 do wait 1");
        for want in ["event 21 waits for 11 to touch, but", "event 22 counts the hits on 7, but", "event 23 counts the hits on 7, but", "event 24 waits for 12 to touch, but there is no piece 12"] {
            assert!(p.iter().any(|t| t.contains(want)), "no \"{want}\": {p:?}");
        }
        assert!(!p.iter().any(|t| t.contains("names list")), "{p:?}");
    }

    /// The AI guide's section on hits and touches, after "Things that come and go" and before "The world", with the
    /// words it adds and its example level reading with no problem.
    #[test]
    fn the_ai_guide_has_hits_and_touches() {
        let guide = include_str!("../../../docs/LEVEL-AI.md");
        let at = guide.find("### Hits and touches").expect("the section");
        assert!(guide.find("### Things that come and go").unwrap() < at && at < guide.find("## The world").unwrap());
        let section = &guide[at..guide.find("## The world").unwrap()];
        for w in ["touch A B [within R]", "hero", "hit PIECE [times N]", "hits PIECE OP N", "hits"] {
            assert!(section.contains(&format!("`{w}")), "the section has no `{w}");
        }
        for w in ["all of phase 4", "this build's own", "part 39", "part 53", "MCP"] {
            assert!(section.contains(w), "the section doesn't say {w}");
        }
        let example = section.split("```").nth(1).expect("its example");
        let (_, problems) = check(&format!("neo-rs level 1\nstart at 0 0 0\n{}", example.trim()), 91000, true);
        assert!(problems.is_empty(), "{problems:?}");
    }
}
