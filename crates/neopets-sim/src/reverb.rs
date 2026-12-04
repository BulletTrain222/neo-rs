//! The SPU effect (reverb) that a music row sends (SPEC-0009 Reverb; SPEC-0031 Reverb send clamp
//! and "The effect types as sounds"): the controller's two sends, each made only when its effect
//! type differs from the type last sent, and a stereo reverb for each core.
//!
//! The preset coefficients of the console's sound library are not on the disc, and SPEC-0031 lets
//! a clean side choose any stereo reverb whose longest delay is near the mode's span (its work
//! area as 16-bit samples at 48 kHz: 0.103, 0.083, 0.193 and 0.298 s for types 1 to 4) and whose
//! tail ends within about twice that span. The reverb here is this build's own: per channel, six
//! damped feedback combs spread from 0.3 to 1.0 of the span, each decaying by 60 dB over twice the
//! span, then two short all-pass diffusers. Its steady gain is 1, so a voice's wet level is its
//! dry level times the return volume (0 to 32,767), as the spec says.

use crate::synth::RATE;

/// Each effect type's work area in bytes (SPEC-0031): type 0 uses none.
pub const AREA: [u32; 5] = [0, 9_920, 8_000, 18_496, 28_640];

/// The span of effect type t in seconds: its work area as 16-bit samples at 48 kHz.
pub fn span(t: i32) -> f32 {
    AREA.get(t.clamp(0, 4) as usize).map_or(0.0, |&b| b as f32 / 2.0 / RATE as f32)
}

/// SPEC-0009 Reverb and SPEC-0031 Reverb send clamp: the type is clamped to at most 4 (no lower
/// clamp) and a return volume outside 0 to 0x7FFF is sent as 0.
pub fn clamp(kind: i32, volume: i32) -> (i32, i32) {
    (kind.min(4), if (0..0x8000).contains(&volume) { volume } else { 0 })
}

/// The controller's two reverb sends (SPEC-0009 Reverb): pair 1 sets the second core (the music
/// bank's), pair 2 the first (the sound block's).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sends {
    /// The type last sent for each pair, compared before the clamp (0 at start-up, after a
    /// synchronous world load and after a movie).
    pub last: [i32; 2],
    /// Each core's effect now: (type after the clamp, return volume).
    pub sent: [(i32, i32); 2],
}

impl Sends {
    /// One controller tick for pair k with the row's (type, volume): sent only when the type
    /// differs from the type last sent, with the volume it carries. A new volume with the same
    /// type is never sent (the quirk of the spec: the earlier volume stays in force).
    pub fn tick(&mut self, k: usize, row: (i32, i32)) {
        if row.0 != self.last[k] {
            self.last[k] = row.0;
            self.sent[k] = clamp(row.0, row.1);
        }
    }

    /// A synchronous world load or a movie: both cached types cleared, so the next row's pairs
    /// are sent in full. The effects themselves keep running until then.
    pub fn clear(&mut self) {
        self.last = [0; 2];
    }
}

#[derive(Clone, Debug, Default)]
struct Comb {
    buf: Vec<f32>,
    at: usize,
    feedback: f32,
    store: f32,
}

impl Comb {
    fn new(len: usize, feedback: f32) -> Self {
        Self { buf: vec![0.0; len.max(1)], at: 0, feedback, store: 0.0 }
    }

    fn run(&mut self, x: f32) -> f32 {
        let y = self.buf[self.at];
        self.store = y * (1.0 - DAMP) + self.store * DAMP;
        self.buf[self.at] = x + self.store * self.feedback;
        self.at = (self.at + 1) % self.buf.len();
        y
    }
}

#[derive(Clone, Debug, Default)]
struct AllPass {
    buf: Vec<f32>,
    at: usize,
}

impl AllPass {
    /// w = x + g w(n - D), y = w(n - D) - g w: unit gain at every frequency.
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.at];
        let w = x + DIFFUSE * b;
        self.buf[self.at] = w;
        self.at = (self.at + 1) % self.buf.len();
        b - DIFFUSE * w
    }
}

/// The combs' delays as parts of the span, for the left and the right channel (the right a little
/// shorter so the two sides differ).
const COMBS: [[f32; 6]; 2] = [[0.30, 0.42, 0.55, 0.68, 0.84, 1.0], [0.31, 0.44, 0.57, 0.66, 0.81, 0.97]];
/// The all-pass diffusers' delays in seconds and their gain, and the combs' damping.
const ALLPASS: [[f32; 2]; 2] = [[0.0051, 0.0017], [0.0047, 0.0019]];
const DIFFUSE: f32 = 0.6;
const DAMP: f32 = 0.25;

/// One core's effect: its type, return volume and delay lines.
#[derive(Clone, Debug, Default)]
pub struct Reverb {
    kind: i32,
    volume: i32,
    combs: [Vec<Comb>; 2],
    allpass: [Vec<AllPass>; 2],
    /// Each side's combs' summed steady gain, so the wet output of a held signal equals its input.
    norm: [f32; 2],
}

impl Reverb {
    /// Set the effect (type after the clamp, return volume). A new type rebuilds the delay lines
    /// (the work area changes size); type 0 or less is no effect.
    pub fn set(&mut self, kind: i32, volume: i32) {
        self.volume = volume.clamp(0, 0x7FFF);
        if kind == self.kind {
            return;
        }
        self.kind = kind;
        let span = span(kind);
        if kind <= 0 || span <= 0.0 {
            *self = Self { kind, volume: self.volume, ..Self::default() };
            return;
        }
        let tail = 2.0 * span;
        let mut norm = [0.0; 2];
        for side in 0..2 {
            self.combs[side] = COMBS[side]
                .iter()
                .map(|&f| {
                    let d = f * span;
                    let g = 10f32.powf(-3.0 * d / tail);
                    norm[side] += 1.0 / (1.0 - g);
                    Comb::new((d * RATE as f32) as usize, g)
                })
                .collect();
            self.allpass[side] = ALLPASS[side].iter().map(|&s| AllPass { buf: vec![0.0; ((s * RATE as f32) as usize).max(1)], at: 0 }).collect();
        }
        self.norm = norm;
    }

    pub fn kind(&self) -> i32 {
        self.kind
    }

    pub fn volume(&self) -> i32 {
        self.volume
    }

    /// One stereo frame of the effect's input (the voices' sends); returns the wet output after
    /// the return volume, in the same units.
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.kind <= 0 || self.norm[0] <= 0.0 {
            return (0.0, 0.0);
        }
        let mut out = [0.0f32; 2];
        for (side, x) in [l, r].into_iter().enumerate() {
            let mut y: f32 = self.combs[side].iter_mut().map(|c| c.run(x)).sum();
            for a in &mut self.allpass[side] {
                y = a.run(y);
            }
            out[side] = y * self.volume as f32 / 32767.0 / self.norm[side];
        }
        (out[0], out[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_and_clamp() {
        // SPEC-0031: type 4 uses 28,640 bytes, about 0.298 s; type 3 about 0.193 s.
        assert!((span(4) - 0.298).abs() < 0.001 && (span(3) - 0.193).abs() < 0.001);
        assert_eq!(span(0), 0.0);
        // SPEC-0009 vectors: (5, 15185) sends type 4, volume 15185; (3, 40000) sends type 3, volume 0.
        assert_eq!(clamp(5, 15185), (4, 15185));
        assert_eq!(clamp(3, 40000), (3, 0));
        // SPEC-0031 vector 1: type -2 passes unchanged.
        assert_eq!(clamp(-2, 100).0, -2);
    }

    #[test]
    fn sends_only_on_a_new_type() {
        // SPEC-0009 Reverb test vector: row A pair 2 (4, 800) is sent; row B (4, 12987) sends
        // nothing and the effect stays at 800; row C (3, 5000) sends (3, 5000).
        let mut s = Sends::default();
        s.tick(1, (4, 800));
        assert_eq!(s.sent[1], (4, 800));
        s.tick(1, (4, 12987));
        assert_eq!(s.sent[1], (4, 800));
        s.tick(1, (3, 5000));
        assert_eq!(s.sent[1], (3, 5000));
        // Types are compared before the clamp: 5 after 4 is sent again (as 4).
        s.tick(0, (4, 12987));
        s.tick(0, (5, 15185));
        assert_eq!(s.sent[0], (4, 15185));
        // A world load clears the cache, so the same row is sent in full again.
        s.tick(0, (5, 12987));
        assert_eq!(s.sent[0], (4, 15185));
        s.clear();
        s.tick(0, (5, 12987));
        assert_eq!(s.sent[0], (4, 12987));
    }

    #[test]
    fn steady_gain_and_tail() {
        // A held input comes back at the return volume's share; the tail of an impulse is down
        // by more than 54 dB from its peak by two and a half spans.
        let mut r = Reverb::default();
        r.set(4, 16384);
        let mut last = (0.0, 0.0);
        for _ in 0..RATE {
            last = r.process(1000.0, 1000.0);
        }
        assert!((last.0 - 500.0).abs() < 1.0 && (last.1 - 500.0).abs() < 1.0, "{last:?}");
        let mut r = Reverb::default();
        r.set(4, 32767);
        let first = r.process(32767.0, 32767.0);
        let mut peak = first.0.abs();
        let end = (2.5 * span(4) * RATE as f32) as usize;
        let mut late = 0.0f32;
        for k in 1..(end + 2_000) {
            let (l, _) = r.process(0.0, 0.0);
            if k < end {
                peak = peak.max(l.abs());
            } else {
                late = late.max(l.abs());
            }
        }
        assert!(peak > 0.0 && late < peak * 0.002, "peak {peak} late {late}");
        // Type 0 is no effect.
        let mut off = Reverb::default();
        off.set(0, 32767);
        assert_eq!(off.process(1000.0, 1000.0), (0.0, 0.0));
    }
}
