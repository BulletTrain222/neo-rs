//! Optional co-op difficulty scaling: this build's own feature, not the original game's
//! behaviour (the original has no difficulty setting).
//!
//! Normal, the default, leaves every enemy as the disc has it. Each higher level stands for a
//! player count and adds, for every player past the first, a fixed share of the disc's figure
//! (the shares add up, they do not compound):
//!
//! | Enemy            | Health per extra player | Damage per extra player |
//! |------------------|-------------------------|-------------------------|
//! | Hostile enemies  | +50%                    | +3%                     |
//! | Bosses           | +85%                    | +10%                    |
//!
//! Auto follows the number of players in the game; it is only on when picked.

/// The levels, in the order the setting steps through them.
pub const NORMAL: u8 = 0;
pub const TWO: u8 = 1;
pub const THREE: u8 = 2;
pub const FOUR: u8 = 3;
pub const AUTO: u8 = 4;
pub const LEVELS: u8 = 5;

/// The most players a level stands for.
pub const MAX_PLAYERS: u32 = 4;

/// The health and damage shares added per extra player.
pub const ENEMY_HEALTH: f32 = 0.50;
pub const ENEMY_DAMAGE: f32 = 0.03;
pub const BOSS_HEALTH: f32 = 0.85;
pub const BOSS_DAMAGE: f32 = 0.10;

/// The setting's name on screen.
pub fn label(level: u8) -> &'static str {
    match level {
        TWO => "2 players",
        THREE => "3 players",
        FOUR => "4 players",
        AUTO => "Auto",
        _ => "Normal",
    }
}

/// The setting's word in the settings file.
pub fn key(level: u8) -> &'static str {
    match level {
        TWO => "2 players",
        THREE => "3 players",
        FOUR => "4 players",
        AUTO => "auto",
        _ => "normal",
    }
}

/// Reads a settings-file word back (None for anything else).
pub fn parse(text: &str) -> Option<u8> {
    (0..LEVELS).find(|&l| key(l).eq_ignore_ascii_case(text.trim()))
}

/// The player count a level scales for: Normal 1, a fixed level its own count, Auto the
/// number of players in the game (1 to 4).
pub fn players(level: u8, party: usize) -> u32 {
    match level {
        TWO => 2,
        THREE => 3,
        FOUR => 4,
        AUTO => (party as u32).clamp(1, MAX_PLAYERS),
        _ => 1,
    }
}

/// The fixed level that matches a party: Normal for one player, else the level of that count.
pub fn recommended(party: usize) -> u8 {
    match party {
        0 | 1 => NORMAL,
        2 => TWO,
        3 => THREE,
        _ => FOUR,
    }
}

/// Whether a level scales for fewer players than are in the game (the co-op reminder).
pub fn below(level: u8, party: usize) -> bool {
    players(level, party) < (party as u32).clamp(1, MAX_PLAYERS)
}

fn extra(players: u32) -> f32 {
    players.clamp(1, MAX_PLAYERS).saturating_sub(1) as f32
}

/// The health factor for an enemy at a player count: 1 + 0.5 per extra player, a boss 0.85.
pub fn health(boss: bool, players: u32) -> f32 {
    1.0 + extra(players) * if boss { BOSS_HEALTH } else { ENEMY_HEALTH }
}

/// The damage factor for an enemy's hit at a player count: 1 + 0.03 per extra player, a boss
/// 0.10.
pub fn damage(boss: bool, players: u32) -> f32 {
    1.0 + extra(players) * if boss { BOSS_DAMAGE } else { ENEMY_DAMAGE }
}

/// An enemy's full health from the disc's figure and its health factor (rounded, at least 1;
/// the disc's figure itself at factor 1).
pub fn full_health(base: i32, factor: f32) -> i32 {
    if factor == 1.0 || base <= 0 {
        return base;
    }
    ((base as f32 * factor).round() as i32).max(1)
}

/// A heal or other health amount scaled the same way (rounded; the amount itself at factor 1).
pub fn amount(base: i32, factor: f32) -> i32 {
    if factor == 1.0 {
        return base;
    }
    (base as f32 * factor).round() as i32
}

/// Health after the full health changes from `old_full` to `new_full`, keeping the enemy's
/// share of its health (a living enemy keeps at least 1).
pub fn rescale(hp: i32, old_full: i32, new_full: i32) -> i32 {
    if old_full <= 0 || old_full == new_full || hp <= 0 {
        return hp;
    }
    let share = hp as f64 / old_full as f64;
    ((share * new_full as f64).round() as i32).clamp(1, new_full.max(1))
}

/// One player's damage carry. The hero's health takes whole points, so a small bonus (3% of a
/// 10-point hit is 0.3) would be lost on every hit; the carry keeps the bonus's fraction and
/// adds a point whenever the fractions make one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carry(pub f32);

impl Carry {
    /// The damage figure after a factor: the figure itself plus the whole points of its bonus
    /// so far (the fraction of the figure itself is left as it was).
    pub fn scale(&mut self, figure: f32, factor: f32) -> f32 {
        if factor == 1.0 || figure <= 0.0 {
            return figure;
        }
        self.0 += figure * (factor - 1.0);
        // A little slack so 0.1 + 0.2 + ... reaches the whole point it should.
        let whole = (self.0 + 1e-4).floor();
        self.0 = (self.0 - whole).max(0.0);
        figure + whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pct(f: f32) -> i32 {
        (f * 100.0).round() as i32
    }

    #[test]
    fn the_chart() {
        let rows: Vec<_> = (1..=4).map(|n| (pct(health(false, n)), pct(damage(false, n)), pct(health(true, n)), pct(damage(true, n)))).collect();
        assert_eq!(rows, vec![(100, 100, 100, 100), (150, 103, 185, 110), (200, 106, 270, 120), (250, 109, 355, 130)]);
        // Added, not compounded: four players is three shares on top of the disc's figure.
        assert_eq!(pct(health(true, 4)), 100 + 3 * 85);
    }

    #[test]
    fn levels_and_players() {
        assert_eq!((0..LEVELS).map(|l| players(l, 3)).collect::<Vec<_>>(), vec![1, 2, 3, 4, 3]);
        assert_eq!(players(AUTO, 0), 1);
        assert_eq!(players(AUTO, 9), 4);
        assert_eq!((1..=4).map(recommended).collect::<Vec<_>>(), vec![NORMAL, TWO, THREE, FOUR]);
        assert!(below(NORMAL, 2));
        assert!(!below(NORMAL, 1));
        assert!(!below(AUTO, 4));
        assert!(below(TWO, 3));
        assert!(!below(FOUR, 2));
        for l in 0..LEVELS {
            assert_eq!(parse(key(l)), Some(l));
        }
        assert_eq!(parse("Auto"), Some(AUTO));
        assert_eq!(parse("hard"), None);
    }

    #[test]
    fn health_rounding_and_rescale() {
        assert_eq!(full_health(40, 1.0), 40);
        assert_eq!(full_health(40, health(false, 2)), 60);
        assert_eq!(full_health(1, health(false, 2)), 2);
        assert_eq!(full_health(0, health(true, 4)), 0);
        assert_eq!(full_health(100, health(true, 3)), 270);
        assert_eq!(amount(10, health(true, 2)), 19);
        // Half health stays half health.
        assert_eq!(rescale(20, 40, 60), 30);
        assert_eq!(rescale(30, 60, 40), 20);
        // A living enemy never drops to 0 from a change; a dead one stays dead.
        assert_eq!(rescale(1, 100, 40), 1);
        assert_eq!(rescale(0, 40, 60), 0);
    }

    #[test]
    fn small_bonuses_add_up() {
        // Ten 10-point hits at +3% take 103 points, not 100.
        let mut c = Carry::default();
        let total: i32 = (0..10).map(|_| c.scale(10.0, damage(false, 2)).trunc() as i32).sum();
        assert_eq!(total, 103);
        // At Normal nothing changes and nothing is carried.
        let mut c = Carry::default();
        assert_eq!(c.scale(7.5, 1.0), 7.5);
        assert_eq!(c, Carry::default());
        // A boss's +10% on a 10-point hit is a whole point each time.
        let mut c = Carry::default();
        assert_eq!(c.scale(10.0, damage(true, 2)), 11.0);
        // The figure's own fraction is left as it was.
        let mut c = Carry::default();
        assert_eq!(c.scale(7.5, damage(true, 4)), 9.5);
    }
}
