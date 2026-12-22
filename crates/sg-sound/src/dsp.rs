//! What all sounds are made of: noise, tones, a filter, a room, and the bytes of a WAV file. No engine in here.

use std::f32::consts::TAU;

/// Samples a second of effects and voices, and of music, which is long and makes do with less.
pub const RATE: u32 = 44_100;
pub const MUSIC: u32 = 32_000;

pub type Wave = Vec<f32>;

/// Xorshift: always the same sounds.
#[derive(Clone, Debug)]
pub struct Chance(u32);
impl Chance {
    pub fn new(seed: u32) -> Chance {
        Chance(seed.wrapping_mul(0x9E37_79B9) | 1)
    }
    /// 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    /// -1 to 1.
    pub fn noise(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

pub fn make(seconds: f32, mut at: impl FnMut(f32) -> f32) -> Wave {
    (0..(seconds * RATE as f32) as usize).map(|i| at(i as f32 / RATE as f32)).collect()
}
/// The first terms of its series: 100 decibels exact and much quicker than the real one, of which music needs a hundred million.
pub fn sine(hz: f32, t: f32) -> f32 {
    let turn = hz * t;
    let part = turn - turn.round();
    let half = if part > 0.25 {
        0.5 - part
    } else if part < -0.25 {
        -0.5 - part
    } else {
        part
    };
    let (x, xx) = (TAU * half, TAU * TAU * half * half);
    x * (1.0 - xx / 6.0 * (1.0 - xx / 20.0 * (1.0 - xx / 42.0 * (1.0 - xx / 72.0))))
}
/// Dies away from 1, `speed` times a second to a third.
pub fn fade(t: f32, speed: f32) -> f32 {
    if t < 0.0 { 0.0 } else { (-t * speed).exp() }
}
/// Up in `rise` seconds, down in the last `fall` of `length`.
pub fn swell(t: f32, length: f32, rise: f32, fall: f32) -> f32 {
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    smooth(t / rise.max(0.001)) * smooth((length - t) / fall.max(0.001))
}

/// A state variable filter that may be moved while it runs.
#[derive(Clone, Debug)]
pub struct Filter {
    rate: f32,
    /// The last frequency and what belongs to it: most stand still, and a tangent is dear.
    was: (f32, f32),
    one: f32,
    two: f32,
}
pub struct Parts {
    pub low: f32,
    /// 1 at its middle, however sharp it is.
    pub band: f32,
    pub high: f32,
}
impl Filter {
    pub fn new(rate: u32) -> Filter {
        Filter { rate: rate as f32, was: (-1.0, 0.0), one: 0.0, two: 0.0 }
    }
    pub fn step(&mut self, x: f32, hz: f32, sharp: f32) -> Parts {
        if self.was.0 != hz {
            self.was = (hz, (std::f32::consts::PI * (hz / self.rate).clamp(0.0001, 0.45)).tan());
        }
        let g = self.was.1;
        let k = 1.0 / sharp.max(0.3);
        let a = 1.0 / (1.0 + g * (g + k));
        let rest = x - self.two;
        let band = a * self.one + g * a * rest;
        let low = self.two + g * a * self.one + g * g * a * rest;
        self.one = 2.0 * band - self.one;
        self.two = 2.0 * low - self.two;
        Parts { low, band: band * k, high: x - k * band - low }
    }
}

/// Noise in a band, dying away.
pub fn puff(seed: u32, seconds: f32, from: f32, to: f32, sharp: f32, speed: f32) -> Wave {
    let (mut dice, mut filter) = (Chance::new(seed), Filter::new(RATE));
    make(seconds, |t| {
        let hz = from * (to / from).powf(t / seconds);
        filter.step(dice.noise(), hz, sharp).band * fade(t, speed) * (t * 900.0).min(1.0)
    })
}
/// A body that is struck: tones (hertz, strength, how fast it dies).
pub fn body(seconds: f32, tones: &[(f32, f32, f32)]) -> Wave {
    make(seconds, |t| tones.iter().map(|(hz, strong, speed)| sine(*hz, t) * strong * fade(t, *speed)).sum())
}
/// A blow on something big: a tone that falls.
pub fn thump(seconds: f32, from: f32, to: f32, speed: f32) -> Wave {
    let mut turn = 0.0f32;
    make(seconds, |t| {
        turn = (turn + (to + (from - to) * fade(t, speed * 3.0)) / RATE as f32).fract();
        (TAU * turn).sin() * fade(t, speed) * (t * 700.0).min(1.0)
    })
}

/// A tone whose pitch goes `from` - `to` in a straight line of octaves, with overtones (times, strength).
pub fn glide(seconds: f32, from: f32, to: f32, over: &[(f32, f32)], shape: impl Fn(f32) -> f32) -> Wave {
    let mut turn = 0.0f32;
    make(seconds, |t| {
        turn = (turn + from * (to / from).powf(t / seconds) / RATE as f32).rem_euclid(1000.0);
        over.iter().map(|(k, strong)| sine(*k, turn) * strong).sum::<f32>() * shape(t)
    })
}
/// Air that rises: a drop or bubble, higher towards its end.
pub fn bubble(hz: f32, long: f32) -> Wave {
    let mut turn = 0.0f32;
    make(long, |t| {
        turn += hz * (1.0 + 0.9 * t / long) / RATE as f32;
        sine(1.0, turn) * fade(t, 3.6 / long) * (t * 400.0).min(1.0)
    })
}
/// Many bubbles by chance, thinning out.
pub fn bubbles(seed: u32, seconds: f32, count: u32, low: f32, high: f32) -> Wave {
    let mut dice = Chance::new(seed);
    let mut out = Wave::new();
    for _ in 0..count {
        let hz = low * (high / low).powf(dice.unit());
        let at = seconds * dice.unit().powf(1.4);
        lay(&mut out, &bubble(hz, dice.between(0.04, 0.13)), at, dice.between(0.3, 1.0));
    }
    out
}
/// Small pieces that fall: many short puffs, fewer and fewer.
pub fn grit(seed: u32, seconds: f32, each: f32, low: f32, high: f32) -> Wave {
    let mut dice = Chance::new(seed);
    let mut out = Wave::new();
    let mut at = 0.0;
    while at < seconds {
        let hz = dice.between(low, high);
        let strong = dice.between(0.2, 1.0) * (1.0 - at / seconds).powf(0.7);
        lay(&mut out, &puff(seed ^ (at * 9000.0) as u32, dice.between(0.02, 0.07), hz, hz * 0.7, 3.0, 60.0), at, strong);
        at += dice.between(0.2, 1.8) / each;
    }
    out
}
/// Struck iron: partials that fit no scale. Small pieces ring high and short.
pub fn iron(hz: f32, long: f32) -> Wave {
    let k = 3.0 / long;
    let tones = [(1.0, 0.8), (1.68, 0.8), (2.72, 0.7), (4.34, 0.5), (6.57, 0.3), (9.1, 0.15)];
    make(long, |t| tones.iter().map(|(m, s)| sine(hz * m, t) * s * fade(t, k * (0.7 + 0.5 * m))).sum())
}
/// Struck glass: clear, high partials that ring on, the lowest strongest.
pub fn glass(hz: f32, long: f32) -> Wave {
    let k = 3.0 / long;
    let tones = [(1.0, 1.0, 1.0), (1.004, 0.4, 0.8), (2.32, 0.4, 2.0), (4.25, 0.22, 3.4), (6.63, 0.1, 5.0)];
    make(long, |t| tones.iter().map(|(m, s, d)| sine(hz * m, t) * s * fade(t, k * d)).sum::<f32>() * (t * 1500.0).min(1.0))
}
/// A singing bowl or a rubbed glass: swells, beats slowly against itself, dies away.
pub fn bowl(hz: f32, long: f32, rise: f32) -> Wave {
    make(long, |t| {
        let pure = sine(hz, t) + 0.8 * sine(hz * 1.0045, t) + 0.28 * sine(hz * 2.71, t) * fade(t, 1.5) + 0.16 * sine(hz * 2.0, t);
        pure * 0.5 * swell(t, long, rise, long - rise)
    })
}
/// Pieces of glass that burst and fall.
pub fn shards(seed: u32, seconds: f32, count: u32, low: f32, high: f32) -> Wave {
    let mut dice = Chance::new(seed);
    let mut out = Wave::new();
    for _ in 0..count {
        let hz = low * (high / low).powf(dice.unit());
        let at = seconds * dice.unit().powf(2.0);
        lay(&mut out, &glass(hz, dice.between(0.07, 0.3)), at, dice.between(0.15, 0.7));
    }
    out
}
/// Brass: many overtones that open with the breath.
pub fn brass(hz: f32, long: f32, rough: f32) -> Wave {
    let (mut turn, mut f) = (0.0f32, Filter::new(RATE));
    make(long, |t| {
        let breath = swell(t, long, 0.09f32.min(long * 0.3), (long * 0.5).min(0.25));
        turn = (turn + hz * (1.0 - 0.03 * fade(t, 25.0) + 0.004 * sine(5.0, t)) / RATE as f32).fract();
        let reed = (turn * 2.0 - 1.0) * (1.0 + rough * sine(27.0, t));
        f.step(reed, hz * (1.5 + 6.0 * breath), 0.9).low * breath
    })
}
/// Steam: noise that opens and shuts.
pub fn steam(seed: u32, long: f32, hz: f32) -> Wave {
    let (mut dice, mut f) = (Chance::new(seed), Filter::new(RATE));
    make(long, |t| f.step(dice.noise(), hz * (1.25 - 0.5 * t / long), 0.8).band * swell(t, long, 0.03, long * 0.7))
}
/// Noise that rises and falls in pitch as it goes by.
pub fn whoosh(seed: u32, long: f32, low: f32, high: f32) -> Wave {
    let (mut dice, mut f) = (Chance::new(seed), Filter::new(RATE));
    make(long, |t| {
        let arc = (std::f32::consts::PI * t / long).sin();
        f.step(dice.noise(), low + (high - low) * arc, 2.2).band * swell(t, long, long * 0.45, long * 0.45)
    })
}

/// Adds `what` at a time in seconds; the wave grows when needed.
pub fn lay(on: &mut Wave, what: &[f32], at: f32, strong: f32) {
    let from = (at.max(0.0) * RATE as f32) as usize;
    if on.len() < from + what.len() {
        on.resize(from + what.len(), 0.0);
    }
    on[from..].iter_mut().zip(what).for_each(|(a, b)| *a += b * strong);
}
pub fn all(parts: &[(f32, f32, Wave)]) -> Wave {
    let mut out = Wave::new();
    parts.iter().for_each(|(at, strong, wave)| lay(&mut out, wave, *at, *strong));
    out
}

/// A stone room round it: four echoes that feed themselves, two that blur. `tail` seconds longer.
pub fn room(wave: &[f32], rate: u32, wet: f32, tail: f32) -> Wave {
    let k = rate as f32 / 44_100.0;
    let mut out = wave.to_vec();
    out.resize(wave.len() + (tail * rate as f32) as usize, 0.0);
    let mut echo = vec![0.0f32; out.len()];
    for (length, back) in [(1557.0, 0.84f32), (1617.0, 0.83), (1789.0, 0.81), (1931.0, 0.8)] {
        let mut line = vec![0.0f32; (length * k) as usize];
        let (mut at, mut dull) = (0, 0.0f32);
        for (e, x) in echo.iter_mut().zip(&out) {
            let heard = line[at];
            dull += (heard - dull) * 0.45;
            line[at] = x + dull * back;
            at = (at + 1) % line.len();
            *e += heard * 0.25;
        }
    }
    for length in [556.0, 225.0] {
        let mut line = vec![0.0f32; (length * k) as usize];
        let mut at = 0;
        for e in &mut echo {
            let heard = line[at];
            let into = *e + heard * 0.5;
            line[at] = into;
            *e = heard - into * 0.5;
            at = (at + 1) % line.len();
        }
    }
    out.iter_mut().zip(&echo).for_each(|(a, e)| *a += e * wet);
    out
}

/// Overtones for deep things: a small loudspeaker has nothing below 120 hertz, but its owner hears the tone that belongs to them.
pub fn warm(mut wave: Wave, drive: f32) -> Wave {
    let top = wave.iter().fold(0.0001f32, |a, s| a.max(s.abs()));
    // Leaning to one side gives the even ones, too.
    wave.iter_mut().for_each(|s| *s = (*s / top * drive + 0.35).tanh() - 0.336);
    wave
}

/// The highest a sample may reach: 3.2 decibels below full.
const TOP: f32 = 0.69;
/// How loud everything is made, in decibels as [`ear`] counts.
const EVEN: f32 = -15.0;

/// How loud it is to an ear: its loudest fifth of a second, deep tones counting less and high ones more (after ITU-R BS.1770).
pub fn ear(wave: &[f32], rate: u32) -> f32 {
    let (mut shelf, mut deep) = (Filter::new(rate), Filter::new(rate));
    let span = rate as usize / 5;
    let power: Vec<f32> = wave
        .iter()
        .map(|x| {
            let bright = x + shelf.step(*x, 1680.0, 0.71).high * 0.585;
            deep.step(bright, 50.0, 0.6).high.powi(2)
        })
        .collect();
    let (mut sum, mut most) = (0.0f64, 0.0f64);
    for i in 0..power.len() {
        sum += f64::from(power[i]);
        if i >= span {
            sum -= f64::from(power[i - span]);
        }
        most = most.max(sum);
    }
    -0.69 + 10.0 * ((most / span as f64) as f32 + 1e-9).log10()
}
/// As loud as all others, never above [`TOP`]: short and sharp ones are pressed together a little rather than left too quiet.
pub fn even(wave: Wave, rate: u32) -> Wave {
    let mut out = finish(wave, 0.8);
    let plain = out.clone();
    let mut gain = 1.0f32;
    for _ in 0..5 {
        out.iter_mut().zip(&plain).for_each(|(o, x)| *o = TOP * (x * gain / TOP).tanh());
        gain = (gain * 10f32.powf((EVEN - ear(&out, rate)) / 20.0)).clamp(0.05, 3.2);
    }
    out
}

/// Even height, soft top, no clicks at both ends.
pub fn finish(mut wave: Wave, peak: f32) -> Wave {
    let mean = wave.iter().sum::<f32>() / wave.len().max(1) as f32;
    let top = wave.iter().fold(0.0001f32, |a, s| a.max((s - mean).abs()));
    let n = wave.len();
    for (i, s) in wave.iter_mut().enumerate() {
        let edge = (i as f32 / 40.0).min((n - 1 - i) as f32 / 500.0).min(1.0);
        *s = ((*s - mean) / top * 1.35).tanh() / 0.874 * peak * edge;
    }
    wave
}

/// A WAV file of 16 bits; `wave` holds one channel, or two by turns.
pub fn wav(wave: &[f32], rate: u32, channels: u16) -> Vec<u8> {
    let size = wave.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + size).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2 * u32::from(channels)).to_le_bytes());
    out.extend_from_slice(&(2 * channels).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&size.to_le_bytes());
    for s in wave {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes());
    }
    out
}
