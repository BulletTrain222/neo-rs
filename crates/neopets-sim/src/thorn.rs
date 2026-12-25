//! The Faerie Sisters' thorn hazards (SPEC-0011 Main-loop launches, Thorn hits; SPEC-0029
//! Layout 1a): five records, each placed where a thorn shot ended. A hazard hurts the hero on
//! contact (then waits 120 ticks), grows for 60 ticks, and is removed by the third hero melee
//! swing that reaches it after the growth (each swing counts once).

pub type Vec3 = [f32; 3];

/// The pool size (SPEC-0029 Layout 1a).
pub const RECORDS: usize = 5;
/// SPEC-0011 Thorn hits: the hazard's look (effect definition 467 of group 3) and its removal
/// effect (470).
pub const EFFECT: i32 = 467;
pub const REMOVED_EFFECT: i32 = 470;
/// Ticks of growth before swings count.
pub const GROW: i32 = 60;
/// Ticks after a contact hit before the next.
pub const REHIT: i32 = 120;
/// The contact radius word (0x2DCB20, 1.0).
pub const RADIUS_WORD: u32 = 0x002D_CB20;
/// The thorn shot's projectile kind (SPEC-0011 Projectile kinds).
pub const SHOT_KIND: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub position: Vec3,
    pub age: i32,
    pub wait: i32,
    pub strikes: i32,
    /// The hero's attack going on has been counted.
    pub struck: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pool {
    pub records: [Option<Hazard>; RECORDS],
}

/// What a hazard tick reports.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The hero touched hazard `i` and takes the thorn damage.
    Contact(usize),
    /// A swing reached hazard `i` and counted (a spark and the hero's hit cue).
    Struck(usize),
    /// Hazard `i` took its last strike and was removed.
    Removed(usize),
}

impl Pool {
    /// Claims the first free record at `at`: its index, or None (nothing spawned) when all five
    /// are in use.
    pub fn spawn(&mut self, at: Vec3) -> Option<usize> {
        let k = self.records.iter().position(|r| r.is_none())?;
        self.records[k] = Some(Hazard { position: at, age: 0, wait: 0, strikes: 0, struck: false });
        Some(k)
    }

    /// Record `k`, if in use.
    pub fn get(&self, k: usize) -> Option<&Hazard> {
        self.records.get(k)?.as_ref()
    }

    /// The records in use whose growth has ended (the effect's particle is held at age 1.0 s).
    pub fn grown(&self) -> impl Iterator<Item = usize> + '_ {
        self.records.iter().enumerate().filter(|(_, r)| r.is_some_and(|h| h.age > GROW)).map(|(k, _)| k)
    }

    pub fn reset(&mut self) {
        self.records = [None; RECORDS];
    }

    pub fn live(&self) -> impl Iterator<Item = &Hazard> {
        self.records.iter().flatten()
    }

    /// One tick: `touches(p)` is the hero body test against a hazard at `p`; `swing` is the
    /// weapon test of the hero's attack (None while he is in no attack state: an attack counts
    /// once, however many swings it chains); `max_hits` is the strike count that removes a hazard.
    pub fn tick(&mut self, touches: &dyn Fn(Vec3) -> bool, swing: Option<&dyn Fn(Vec3) -> bool>, max_hits: i32) -> Vec<Event> {
        let mut out = Vec::new();
        for (i, slot) in self.records.iter_mut().enumerate() {
            let Some(h) = slot.as_mut() else { continue };
            h.age += 1;
            if h.wait > 0 {
                h.wait -= 1;
            } else if touches(h.position) {
                h.wait = REHIT;
                out.push(Event::Contact(i));
            }
            h.struck &= swing.is_some();
            if h.age > GROW {
                if let Some(reaches) = swing {
                    if !h.struck && reaches(h.position) {
                        h.struck = true;
                        h.strikes += 1;
                        out.push(Event::Struck(i));
                        if h.strikes >= max_hits {
                            *slot = None;
                            out.push(Event::Removed(i));
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_swings_remove_after_growth() {
        let mut p = Pool::default();
        assert!(p.spawn([0.0; 3]).is_some());
        let no = |_: Vec3| false;
        let yes = |_: Vec3| true;
        // A swing during the growth does not count.
        p.tick(&no, Some(&yes), 3);
        for _ in 0..GROW {
            p.tick(&no, None, 3);
        }
        // Two separate attacks, each held for several ticks, count twice.
        for _ in 0..2 {
            assert_eq!(p.tick(&no, Some(&yes), 3), vec![Event::Struck(0)]);
            for _ in 0..4 {
                assert!(p.tick(&no, Some(&yes), 3).is_empty());
            }
            p.tick(&no, None, 3);
        }
        assert_eq!(p.live().next().map(|h| h.strikes), Some(2));
        assert_eq!(p.tick(&no, Some(&yes), 3), vec![Event::Struck(0), Event::Removed(0)]);
        assert_eq!(p.live().count(), 0);
    }

    #[test]
    fn contact_waits_and_pool_fills() {
        let mut p = Pool::default();
        p.spawn([0.0; 3]);
        let yes = |_: Vec3| true;
        let hits = (0..=REHIT + 1).filter(|_| !p.tick(&yes, None, 3).is_empty()).count();
        assert_eq!(hits, 2);
        for _ in 1..RECORDS {
            assert!(p.spawn([1.0; 3]).is_some());
        }
        assert!(p.spawn([2.0; 3]).is_none());
    }
}
