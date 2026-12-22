//! Answers: what somebody says when chosen or sent. Never words. The crews of the Rigfolk hum, their machines toot; the Brine bubble,
//! click and call; the Vitrine ring.

use crate::dsp::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Rig,
    Brine,
    Vit,
}
impl Side {
    pub const ALL: [Side; 3] = [Side::Rig, Side::Brine, Side::Vit];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Throat {
    /// People of the Rigfolk.
    Hum,
    /// Their machines.
    Toot,
    Sea,
    Glass,
}
impl Throat {
    pub const ALL: [Throat; 4] = [Throat::Hum, Throat::Toot, Throat::Sea, Throat::Glass];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mood {
    /// "Yes?"
    Asked,
    /// "On my way."
    Going,
    /// "At them!"
    Angry,
    /// A machine's crew or an animal is hurt to death; the other two peoples fall in their own way.
    Falling,
}
impl Mood {
    pub const ALL: [Mood; 4] = [Mood::Asked, Mood::Going, Mood::Angry, Mood::Falling];
    pub fn takes(self) -> u32 {
        if matches!(self, Mood::Asked | Mood::Going) { 3 } else { 2 }
    }
}

const AH: [f32; 3] = [730.0, 1090.0, 2440.0];
const OH: [f32; 3] = [500.0, 840.0, 2410.0];
const OO: [f32; 3] = [310.0, 720.0, 2240.0];
const EH: [f32; 3] = [530.0, 1840.0, 2480.0];
const MM: [f32; 3] = [260.0, 1050.0, 2200.0];

struct Call {
    long: f32,
    /// Hertz at the start, the middle and the end.
    pitch: [f32; 3],
    /// The mouth moves from one to the other.
    mouth: [[f32; 3]; 2],
    /// Hollows are smaller in small ones: above 1.
    size: f32,
    rough: f32,
    breath: f32,
}
/// A buzz whose pitch bends, through three hollows of a mouth.
fn call(c: &Call, seed: u32) -> Wave {
    let mut dice = Chance::new(seed);
    let mut hollows = [Filter::new(RATE), Filter::new(RATE), Filter::new(RATE)];
    let (mut turn, mut shake) = (0.0f32, 0.0f32);
    make(c.long, |t| {
        let part = t / c.long;
        let [a, b, z] = c.pitch;
        let hz = if part < 0.4 { a + (b - a) * part / 0.4 } else { b + (z - b) * (part - 0.4) / 0.6 };
        shake += (dice.noise() - shake) * 0.004;
        turn = (turn + hz * (1.0 + shake * c.rough * 6.0 + 0.006 * sine(5.5, t)) / RATE as f32).fract();
        let folds = (1.0 - turn * 2.0) - 0.4 * (std::f32::consts::TAU * turn).sin();
        let source = folds + dice.noise() * c.breath;
        let voice: f32 = (0..3)
            .map(|i| {
                let hollow = (c.mouth[0][i] + (c.mouth[1][i] - c.mouth[0][i]) * part) * c.size;
                hollows[i].step(source, hollow, 6.0 + 2.0 * i as f32).band * [1.0, 0.7, 0.3][i]
            })
            .sum();
        (voice + folds * 0.08) * swell(t, c.long, 0.03, c.long * 0.4)
    })
}

/// `size` 0 to 2: small, middle, large.
pub fn answer(throat: Throat, size: u8, mood: Mood, take: u32) -> Wave {
    let size = usize::from(size.min(2));
    let seed = 700 + take * 17 + size as u32 * 131 + mood as u32 * 977 + throat as u32 * 3301;
    match throat {
        Throat::Hum => hum(size, mood, take, seed),
        Throat::Toot => toot(size, mood, take, seed),
        Throat::Sea => sea(size, mood, take, seed),
        Throat::Glass => ring(size, mood, take, seed),
    }
}

/// Syllables hummed through a scarf: a little tune of two to four tones.
fn hum(size: usize, mood: Mood, take: u32, seed: u32) -> Wave {
    let base = [196.0, 165.0, 131.0][size];
    // Half tones, seconds, mouths.
    let tune: &[(f32, f32, [f32; 3], [f32; 3])] = match (mood, take) {
        (Mood::Asked, 0) => &[(0.0, 0.13, MM, OH), (5.0, 0.2, MM, AH)],
        (Mood::Asked, 1) => &[(4.0, 0.24, MM, EH)],
        (Mood::Asked, _) => &[(0.0, 0.1, MM, AH), (2.0, 0.1, MM, AH), (7.0, 0.2, OH, OO)],
        (Mood::Going, 0) => &[(7.0, 0.12, MM, EH), (4.0, 0.12, MM, OH), (0.0, 0.2, MM, AH)],
        (Mood::Going, 1) => &[(5.0, 0.11, OH, AH), (5.0, 0.18, MM, OH)],
        (Mood::Going, _) => &[(0.0, 0.1, MM, OO), (4.0, 0.1, MM, OO), (2.0, 0.1, MM, OO), (0.0, 0.17, MM, AH)],
        (Mood::Angry, 0) => &[(0.0, 0.1, MM, AH), (0.0, 0.1, MM, AH), (8.0, 0.26, OH, AH)],
        (Mood::Angry, _) => &[(7.0, 0.12, EH, AH), (10.0, 0.28, OH, AH)],
        (Mood::Falling, 0) => &[(8.0, 0.4, AH, OO)],
        (Mood::Falling, _) => &[(10.0, 0.12, EH, AH), (4.0, 0.36, AH, OO)],
    };
    let (rough, breath) = if matches!(mood, Mood::Angry | Mood::Falling) { (0.4, 0.3) } else { (0.12, 0.08) };
    let mut out = Wave::new();
    let mut at = 0.0;
    for (i, (tone, long, a, b)) in tune.iter().enumerate() {
        let hz = base * 2f32.powf(tone / 12.0);
        let last = i + 1 == tune.len();
        let end = match mood {
            Mood::Asked if last => 1.1,
            Mood::Falling if last => 0.55,
            _ => 0.95,
        };
        let c = Call { long: *long, pitch: [hz * 0.95, hz, hz * end], mouth: [*a, *b], size: [1.12, 1.0, 0.88][size], rough, breath };
        lay(&mut out, &call(&c, seed + i as u32), at, 1.0);
        at += long * 0.92;
    }
    // Breath and tool belt: they stand beside something of iron.
    lay(&mut out, &iron(1900.0 - 300.0 * size as f32 + 90.0 * take as f32, 0.09), at - 0.03, 0.14);
    room(&out, RATE, 0.12, 0.1)
}

/// A squeeze horn, a lorry's horn, a ship's horn; an engine under it, something that clanks.
fn toot(size: usize, mood: Mood, take: u32, seed: u32) -> Wave {
    let base = [392.0, 233.0, 98.0][size];
    let slow = [1.0, 1.15, 1.7][size];
    let tune: &[(f32, f32, f32)] = match (mood, take) {
        // At, half tones, seconds.
        (Mood::Asked, 0) => &[(0.0, 0.0, 0.1), (0.13, 5.0, 0.16)],
        (Mood::Asked, 1) => &[(0.0, 5.0, 0.2)],
        (Mood::Asked, _) => &[(0.0, 0.0, 0.08), (0.1, 0.0, 0.14)],
        (Mood::Going, 0) => &[(0.0, 5.0, 0.1), (0.13, 0.0, 0.18)],
        (Mood::Going, 1) => &[(0.0, 0.0, 0.22)],
        (Mood::Going, _) => &[(0.0, 2.0, 0.08), (0.11, 2.0, 0.08), (0.22, 5.0, 0.14)],
        (Mood::Angry, 0) => &[(0.0, 0.0, 0.09), (0.11, 0.0, 0.09), (0.22, 1.0, 0.3)],
        (Mood::Angry, _) => &[(0.0, 6.0, 0.34)],
        (Mood::Falling, 0) => &[(0.0, 3.0, 0.12), (0.1, -2.0, 0.4)],
        (Mood::Falling, _) => &[(0.0, 0.0, 0.5)],
    };
    let mut out = Wave::new();
    let mut end = 0.0f32;
    for (at, tone, long) in tune {
        let hz = base * 2f32.powf(tone / 12.0);
        let (at, long) = (at * slow, long * slow);
        if mood == Mood::Falling {
            // The air runs out of it.
            lay(
                &mut out,
                &glide(long, hz, hz * 0.6, &[(1.0, 0.6), (2.0, 0.4), (3.0, 0.35), (5.0, 0.2)], |t| swell(t, long, 0.03, long * 0.6)),
                at,
                0.8,
            );
        } else {
            // Two horns side by side, a fourth apart when they are cross.
            lay(&mut out, &brass(hz, long, 0.25), at, 0.8);
            lay(&mut out, &brass(hz * if mood == Mood::Angry { 1.26 } else { 1.498 }, long, 0.1), at + 0.008, 0.5);
        }
        end = end.max(at + long);
    }
    let beat = [34.0, 26.0, 15.0][size];
    let mut engine = Filter::new(RATE);
    let mut dice = Chance::new(seed);
    let long = end + 0.18;
    let chug = make(long, |t| {
        let push = (1.0 - (beat * (1.0 + 0.4 * t) * t).fract()).powi(4);
        engine.step(dice.noise() * push, [420.0, 260.0, 150.0][size], 1.4).band * swell(t, long, 0.04, 0.2)
    });
    lay(&mut out, &chug, 0.0, 1.1);
    lay(&mut out, &iron([1250.0, 760.0, 410.0][size] * (1.0 + 0.07 * take as f32), [0.14, 0.25, 0.5][size]), end * 0.8, 0.28);
    room(&out, RATE, 0.15 + 0.08 * size as f32, 0.15 + 0.15 * size as f32)
}

/// Small ones click and blub, middle ones gulp and chirp, the largest call like whales.
fn sea(size: usize, mood: Mood, take: u32, seed: u32) -> Wave {
    let mut dice = Chance::new(seed);
    let mut out = Wave::new();
    let k = 1.0 + 0.09 * take as f32;
    // Which way the voice goes says what it means.
    let (from, to) = match mood {
        Mood::Asked => (1.0, 1.55),
        Mood::Going => (1.35, 1.0),
        Mood::Angry => (0.8, 1.9),
        Mood::Falling => (1.5, 0.5),
    };
    match size {
        0 => {
            let count = [4, 5, 7, 6][mood as usize] + take;
            let mut at = 0.0;
            for i in 0..count {
                let part = i as f32 / count as f32;
                let hz = 520.0 * k * (from + (to - from) * part);
                lay(&mut out, &bubble(hz, 0.09), at, 0.9);
                lay(&mut out, &puff(seed + i, 0.03, hz * 5.0, hz * 3.6, 7.0, 90.0), at + 0.01, 0.9);
                at += dice.between(0.035, 0.075);
            }
        }
        1 => {
            let long = 0.34 + 0.05 * take as f32;
            let hz = 230.0 * k;
            // Formants under water: a hollow that opens.
            let (mut f, mut turn) = (Filter::new(RATE), 0.0f32);
            let voice = make(long, |t| {
                let part = t / long;
                turn = (turn + hz * (from + (to - from) * part) * (1.0 + 0.05 * sine(23.0, t)) / RATE as f32).fract();
                f.step(1.0 - 2.0 * turn, 420.0 + 900.0 * (std::f32::consts::PI * part).sin(), 4.0).band * swell(t, long, 0.04, long * 0.5)
            });
            lay(&mut out, &voice, 0.0, 1.0);
            lay(&mut out, &bubbles(seed, long, 7, 260.0, 900.0), 0.03, 0.5);
            if mood == Mood::Angry {
                for i in 0..4 {
                    lay(&mut out, &puff(seed + i, 0.04, 2400.0, 1700.0, 8.0, 70.0), 0.05 * i as f32, 0.8);
                }
            }
        }
        _ => {
            let long = 0.95 + 0.15 * take as f32;
            let hz = 118.0 * k;
            let song = |k: f32, bend: f32| {
                glide(long, hz * from * k, hz * to * k * bend, &[(1.0, 1.0), (2.0, 0.55), (3.0, 0.3), (4.0, 0.18), (6.0, 0.08)], |t| {
                    swell(t, long, 0.18, long * 0.5) * (1.0 + 0.25 * sine(7.0, t))
                })
            };
            lay(&mut out, &song(1.0, 1.0), 0.0, 0.8);
            lay(&mut out, &song(2.98, 0.9), 0.12, 0.28);
            lay(&mut out, &bubbles(seed, long, 9, 120.0, 420.0), 0.1, 0.4);
            if mood == Mood::Angry {
                lay(&mut out, &warm(thump(0.4, 120.0, 45.0, 9.0), 2.0), 0.0, 0.5);
            }
        }
    }
    room(&out, RATE, 0.25 + 0.15 * size as f32, 0.2 + 0.25 * size as f32)
}

/// Rubbed glasses and struck bowls: the larger, the deeper. Chords open upwards for yes, close downwards for the way, clash for a fight.
fn ring(size: usize, mood: Mood, take: u32, seed: u32) -> Wave {
    let base = [880.0, 493.9, 246.9][size];
    let long = [0.45, 0.65, 1.1][size];
    let tune: &[(f32, f32)] = match (mood, take) {
        // At, half tones.
        (Mood::Asked, 0) => &[(0.0, 0.0), (0.09, 7.0)],
        (Mood::Asked, 1) => &[(0.0, 4.0), (0.08, 11.0)],
        (Mood::Asked, _) => &[(0.0, 0.0), (0.06, 4.0), (0.12, 9.0)],
        (Mood::Going, 0) => &[(0.0, 7.0), (0.09, 0.0)],
        (Mood::Going, 1) => &[(0.0, 9.0), (0.08, 4.0), (0.16, 2.0)],
        (Mood::Going, _) => &[(0.0, 4.0), (0.1, 4.0)],
        (Mood::Angry, 0) => &[(0.0, 0.0), (0.04, 6.0), (0.08, 12.0)],
        (Mood::Angry, _) => &[(0.0, 11.0), (0.05, 5.0), (0.1, 12.0)],
        (Mood::Falling, _) => &[(0.0, 7.0), (0.07, 1.0), (0.16, -4.0)],
    };
    let mut out = Wave::new();
    for (at, tone) in tune {
        let hz = base * 2f32.powf(tone / 12.0);
        let at = at * (1.0 + 0.4 * size as f32);
        lay(&mut out, &bowl(hz, long, if size == 2 { 0.09 } else { 0.03 }), at, 0.7);
        lay(&mut out, &glass(hz * 2.0, long * 0.6), at, if mood == Mood::Angry { 0.5 } else { 0.22 });
    }
    if matches!(mood, Mood::Angry | Mood::Falling) {
        lay(&mut out, &puff(seed, 0.12, 7000.0, 4200.0, 2.0, 24.0), 0.0, 0.4);
    }
    // A breath over the rim, so that it is a voice and not a bell.
    let mut air = Filter::new(RATE);
    let mut dice = Chance::new(seed);
    let rim = make(long, |t| air.step(dice.noise(), base * 2.0, 14.0).band * swell(t, long, 0.08, long * 0.6));
    lay(&mut out, &rim, 0.0, 0.5);
    room(&out, RATE, 0.35, 0.35)
}

/// A building of this people is chosen: a wagon that settles, a well that gurgles, a pane that is touched.
pub fn house(side: Side, take: u32) -> Wave {
    let k = 1.0 + 0.08 * take as f32;
    let out = match side {
        Side::Rig => all(&[
            (0.0, 0.7, warm(thump(0.2, 180.0 * k, 80.0, 20.0), 1.8)),
            (0.02, 0.5, iron(310.0 * k, 0.5)),
            (0.09, 0.5, steam(720 + take, 0.35, 3000.0)),
        ]),
        Side::Brine => all(&[
            (0.0, 0.9, bubbles(740 + take, 0.5, 14, 110.0, 520.0)),
            (0.0, 0.5, glide(0.5, 90.0 * k, 130.0 * k, &[(1.0, 1.0), (2.0, 0.6), (3.0, 0.3)], |t| swell(t, 0.5, 0.12, 0.3))),
        ]),
        Side::Vit => {
            all(&[(0.0, 0.8, bowl(329.6 * k, 1.1, 0.04)), (0.03, 0.4, glass(987.8 * k, 0.6)), (0.0, 0.3, bowl(164.8 * k, 1.1, 0.1))])
        }
    };
    room(&out, RATE, 0.3, 0.3)
}
