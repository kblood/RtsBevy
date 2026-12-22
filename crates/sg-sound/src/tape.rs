//! A wave with two sides that goes round, and the instruments that play on it. What rings on past the end is heard at the start, so
//! a piece can be repeated for ever. Everything is counted in beats.

use crate::dsp::*;

pub struct Tape {
    left: Vec<f32>,
    right: Vec<f32>,
    /// Seconds.
    pub beat: f32,
}
impl Tape {
    pub fn new(beats: f32, beat: f32) -> Tape {
        let n = (beats * beat * MUSIC as f32).round() as usize;
        Tape { left: vec![0.0; n], right: vec![0.0; n], beat }
    }
    /// `at` in beats, `long` in seconds, `pan` -1 to 1.
    pub fn note(&mut self, at: f32, long: f32, strong: f32, pan: f32, mut sound: impl FnMut(f32) -> f32) {
        let (n, from) = (self.left.len(), (at * self.beat * MUSIC as f32) as usize);
        let turn = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (l, r) = (turn.cos() * strong, turn.sin() * strong);
        let many = ((long * MUSIC as f32) as usize).min(n);
        for i in 0..many {
            // Never a click, however suddenly a sound ends.
            let edge = ((many - i) as f32 / 200.0).min(1.0);
            let s = sound(i as f32 / MUSIC as f32) * edge;
            let to = (from + i) % n;
            self.left[to] += s * l;
            self.right[to] += s * r;
        }
    }
    /// A room round it, a little different on both sides; both sides by turns; `loud` in decibels to an ear.
    pub fn done(self, wet: f32, loud: f32) -> Wave {
        // Played twice, the second time is kept: so the echoes go round, too.
        let round = |wave: &[f32], skew: usize| {
            let n = wave.len();
            let twice: Wave = (0..2 * n).map(|i| wave[(i + n - skew) % n]).collect();
            let mut out = room(&twice, MUSIC, wet, 0.0).split_off(n);
            // Take the dry part back to its place.
            out.iter_mut().zip(wave).zip(&twice).for_each(|((o, dry), late)| *o += dry - late);
            out
        };
        let (left, right) = (round(&self.left, 0), round(&self.right, 211));
        let mut gain = 1.0f32;
        let mut out = Wave::new();
        for _ in 0..3 {
            // The highest peaks are rounded off, so that they do not decide how loud all the rest is.
            let press = |x: &f32| 0.69 * (x * gain / 0.69).tanh();
            let (l, r): (Wave, Wave) = (left.iter().map(press).collect(), right.iter().map(press).collect());
            gain *= 10f32.powf((loud - 0.5 * (ear(&l, MUSIC) + ear(&r, MUSIC))) / 20.0);
            out = l.into_iter().zip(r).flat_map(|(l, r)| [l, r]).collect();
        }
        out
    }

    // ---- Rigfolk ----
    /// Reeds of an accordion: two a little apart, through a box, with the breath of the bellows.
    pub fn reed(&mut self, at: f32, beats: f32, hz: f32, strong: f32, pan: f32) {
        let long = beats * self.beat;
        let (mut a, mut b, mut f) = (0.0f32, 0.3f32, Filter::new(MUSIC));
        self.note(at, long + 0.05, strong, pan, |t| {
            a = (a + hz * 0.997 / MUSIC as f32).fract();
            b = (b + hz * 1.0055 / MUSIC as f32).fract();
            let pulse = |x: f32| if x < 0.32 { 1.0 } else { -0.47 };
            let bellows = swell(t, long, 0.035, 0.09) * (0.86 + 0.14 * sine(4.6, t));
            f.step(pulse(a) + 0.8 * pulse(b), (hz * 4.0).min(3200.0), 0.8).low * bellows * 0.5
        });
    }
    /// A fat brass bass that is short of breath.
    pub fn tuba(&mut self, at: f32, beats: f32, hz: f32, strong: f32) {
        let long = beats * self.beat;
        let (mut turn, mut f) = (0.0f32, Filter::new(MUSIC));
        self.note(at, long, strong, 0.0, |t| {
            turn = (turn + hz * (1.0 - 0.04 * fade(t, 30.0)) / MUSIC as f32).fract();
            let breath = swell(t, long, 0.03, long * 0.5);
            f.step(turn * 2.0 - 1.0, hz * (1.6 + 4.0 * breath), 1.0).low * breath
        });
    }
    /// Something of iron: `hz` 300 is a girder, 3000 a spoon.
    pub fn metal(&mut self, at: f32, hz: f32, long: f32, strong: f32, pan: f32) {
        let tones = [(1.0, 0.8), (1.68, 0.8), (2.72, 0.6), (4.34, 0.35)];
        self.note(at, long, strong, pan, |t| {
            tones.iter().filter(|x| x.0 * hz < 14_000.0).map(|(m, s)| sine(hz * m, t) * s * fade(t, (3.0 + m) / long)).sum()
        });
    }
    /// A chain that is shaken.
    pub fn chain(&mut self, at: f32, strong: f32, pan: f32) {
        let (mut dice, mut f) = (Chance::new((at * 97.0) as u32 + 3), Filter::new(MUSIC));
        self.note(at, 0.09, strong, pan, |t| f.step(dice.noise(), 6800.0, 1.6).band * swell(t, 0.09, 0.02, 0.06));
    }
    // ---- drums ----
    pub fn drum(&mut self, at: f32, hz: f32, long: f32, strong: f32, pan: f32) {
        let mut turn = 0.0f32;
        let (mut dice, mut f) = (Chance::new((at * 131.0) as u32 + 7), Filter::new(MUSIC));
        self.note(at, long, strong, pan, |t| {
            turn += hz * (1.0 + 1.5 * fade(t, 32.0)) / MUSIC as f32;
            sine(1.0, turn) * fade(t, 4.5 / long) * (t * 600.0).min(1.0) + f.step(dice.noise(), hz * 14.0, 1.0).band * 0.4 * fade(t, 50.0)
        });
    }
    // ---- Brine ----
    /// A drop with two echoes that wander to the other side.
    pub fn drop(&mut self, at: f32, hz: f32, strong: f32, pan: f32) {
        for (i, k) in [1.0, 0.42, 0.18].into_iter().enumerate() {
            let mut turn = 0.0f32;
            self.note(at + 1.5 * i as f32, 0.5, strong * k, pan * (1.0 - i as f32), |t| {
                turn += hz * (1.0 - 0.35 * fade(t, 60.0)) / MUSIC as f32;
                (sine(1.0, turn) + 0.18 * sine(2.0, turn)) * fade(t, 8.0) * (t * 500.0).min(1.0)
            });
        }
    }
    /// A horn from far down: soft, slow, few overtones that open late.
    pub fn deep_horn(&mut self, at: f32, beats: f32, hz: f32, strong: f32, pan: f32) {
        let long = beats * self.beat;
        let (mut a, mut b, mut f) = (0.0f32, 0.5f32, Filter::new(MUSIC));
        self.note(at, long, strong, pan, |t| {
            let bend = 1.0 - 0.03 * fade(t, 5.0) + 0.003 * sine(4.2, t);
            a = (a + hz * bend / MUSIC as f32).fract();
            b = (b + hz * bend * 1.004 / MUSIC as f32).fract();
            let breath = swell(t, long, long * 0.3, long * 0.45);
            f.step((a + b) - 1.0, hz * (1.3 + 3.2 * breath * breath), 0.8).low * breath
        });
    }
    /// Water that breathes.
    pub fn surf(&mut self, at: f32, beats: f32, strong: f32, pan: f32) {
        let long = beats * self.beat;
        let (mut dice, mut f) = (Chance::new((at * 11.0) as u32 + 19), Filter::new(MUSIC));
        self.note(at, long, strong, pan, |t| {
            let wave = swell(t, long, long * 0.45, long * 0.5);
            f.step(dice.noise(), 250.0 + 900.0 * wave, 0.6).low * wave
        });
    }
    /// Something large that sings far away: from one tone to another.
    pub fn whale(&mut self, at: f32, beats: f32, from: f32, to: f32, strong: f32, pan: f32) {
        let long = beats * self.beat;
        let mut turn = 0.0f32;
        self.note(at, long, strong, pan, |t| {
            let part = swell(t, 2.0 * long, long, 0.01);
            turn = (turn + from * (to / from).powf(part) * (1.0 + 0.012 * sine(5.0, t)) / MUSIC as f32).fract();
            (sine(1.0, turn) + 0.35 * sine(2.0, turn) + 0.15 * sine(3.0, turn)) * swell(t, long, long * 0.3, long * 0.4)
        });
    }
    /// Claws and shells knocked together.
    pub fn knock(&mut self, at: f32, hz: f32, strong: f32, pan: f32) {
        self.note(at, 0.09, strong, pan, |t| (sine(hz, t) + 0.5 * sine(hz * 2.4, t)) * fade(t, 55.0));
    }
    // ---- Vitrine ----
    /// A struck glass.
    pub fn glass(&mut self, at: f32, hz: f32, long: f32, strong: f32, pan: f32) {
        let tones = [(1.0, 1.0, 1.0), (1.003, 0.4, 0.8), (2.32, 0.3, 2.2), (4.25, 0.16, 4.0)];
        self.note(at, long, strong, pan, |t| {
            tones.iter().filter(|x| x.0 * hz < 14_000.0).map(|(m, s, d)| sine(hz * m, t) * s * fade(t, 3.6 * d / long)).sum::<f32>()
                * (t * 900.0).min(1.0)
        });
    }
    /// A rubbed glass that swells and beats against its neighbour.
    pub fn bowl(&mut self, at: f32, beats: f32, hz: f32, strong: f32, pan: f32) {
        let long = beats * self.beat;
        self.note(at, long, strong, pan, |t| {
            (sine(hz, t) + 0.8 * sine(hz * 1.0035, t) + 0.2 * sine(hz * 2.0, t) + 0.1 * sine(hz * 2.71, t))
                * 0.5
                * swell(t, long, long * 0.35, long * 0.5)
        });
    }
    /// A few low strings, for a fight.
    pub fn strings(&mut self, at: f32, beats: f32, hz: f32, strong: f32, pan: f32, bright: f32) {
        let long = beats * self.beat;
        let mut dice = Chance::new((at * 53.0 + hz) as u32);
        let mut turns = [dice.unit(), dice.unit(), dice.unit()];
        let mut f = Filter::new(MUSIC);
        self.note(at, long, strong, pan, |t| {
            let mut saw = 0.0;
            for (turn, off) in turns.iter_mut().zip([0.996, 1.0, 1.0045]) {
                *turn = (*turn + hz * off / MUSIC as f32).fract();
                saw += *turn * 2.0 - 1.0;
            }
            let bow = swell(t, long, 0.02 + long * 0.1, long * 0.4);
            f.step(saw * 0.4, hz * 2.0 + bright * bow, 0.8).low * bow
        });
    }
}
