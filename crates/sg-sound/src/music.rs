//! Four pieces, our own. Each people has a mode, a beat and instruments; its calm and its fighting layer are equally long, share beat
//! and chords, and run side by side, so that one can be faded into the other at any moment. A small tune of six tones (1 5 6 5 3 2)
//! comes back in all of them.

use crate::{dsp::Wave, tape::Tape};

/// Seven tones of a mode in half tones from its first.
type Mode = [i32; 7];
const MIXOLYDIAN: Mode = [0, 2, 4, 5, 7, 9, 10];
const PHRYGIAN: Mode = [0, 1, 3, 5, 7, 8, 10];
const LYDIAN: Mode = [0, 2, 4, 6, 7, 9, 11];

/// Step 0 is the first tone, 7 the octave, -1 the one below.
fn hz(first: f32, mode: &Mode, step: i32) -> f32 {
    let tone = mode[step.rem_euclid(7) as usize] + 12 * step.div_euclid(7);
    first * 2f32.powf(tone as f32 / 12.0)
}

// ---- Rigfolk: G mixolydian, 92 beats, a lazy shuffle, 16 bars of four ----
const SHUFFLE: f32 = 60.0 / 92.0;
/// Roots, one for each bar, as steps of the mode.
const ROAD: [i32; 16] = [0, 0, 6, 3, 0, 0, 6, 0, 5, 5, 3, 0, 6, 3, 4, 0];
/// The second of two quavers comes late.
fn swing(half: usize) -> f32 {
    (half / 2) as f32 + if half % 2 == 1 { 0.64 } else { 0.0 }
}
fn road_chord(t: &mut Tape, bar: usize, at: f32, beats: f32, strong: f32) {
    let root = ROAD[bar] - if ROAD[bar] > 3 { 7 } else { 0 };
    for (i, step) in [0, 2, 4].into_iter().enumerate() {
        t.reed(bar as f32 * 4.0 + at, beats, hz(196.0, &MIXOLYDIAN, root + step), strong, -0.35 + 0.1 * i as f32);
    }
}
fn road_bass(t: &mut Tape, bar: usize, strong: f32) {
    let root = ROAD[bar] - 7;
    let start = bar as f32 * 4.0;
    t.tuba(start, 0.9, hz(98.0, &MIXOLYDIAN, root), strong);
    t.tuba(start + 2.0, 0.9, hz(98.0, &MIXOLYDIAN, root - 3), strong * 0.85);
    if bar % 4 == 3 {
        t.tuba(start + 3.0 + 0.64, 0.4, hz(98.0, &MIXOLYDIAN, root - 1), strong * 0.6);
    }
}
pub fn rig_calm() -> Wave {
    let mut t = Tape::new(64.0, SHUFFLE);
    for bar in 0..16 {
        let start = bar as f32 * 4.0;
        road_bass(&mut t, bar, 0.44);
        for beat in [1.0, 3.0] {
            road_chord(&mut t, bar, beat, 0.34, 0.19);
            if beat > 2.0 {
                road_chord(&mut t, bar, beat + 0.64, 0.2, 0.09);
            }
        }
        for half in 0..8 {
            t.chain(start + swing(half), if half % 2 == 1 { 0.2 } else { 0.1 }, 0.5);
        }
        t.metal(start + 1.0, 1150.0, 0.16, 0.12, 0.35);
        t.metal(start + 3.0, 980.0, 0.2, 0.14, 0.35);
        if bar % 2 == 1 {
            t.metal(start + 3.64, 2100.0, 0.3, 0.08, -0.55);
        }
    }
    // (bar, beat, beats, step). The accordion sings, rests, answers.
    #[rustfmt::skip]
    let song: &[(f32, f32, f32, i32)] = &[
        (0., 0., 0.6, 0), (0., 0.64, 1.2, 4), (0., 2., 0.6, 5), (0., 2.64, 0.5, 4), (0., 3.3, 1.1, 2), (1., 0.64, 1.8, 1),
        (2., 0., 0.6, 1), (2., 0.64, 0.4, 2), (2., 1., 1.4, 3), (2., 2.64, 0.5, 2), (2., 3., 0.6, 1), (3., 0., 2.4, 0),
        (4., 0., 0.6, 0), (4., 0.64, 1.2, 4), (4., 2., 0.6, 5), (4., 2.64, 0.5, 6), (4., 3.3, 1.1, 7), (5., 0.64, 1.8, 5),
        (6., 0., 0.6, 6), (6., 0.64, 0.4, 5), (6., 1., 1.0, 4), (6., 2., 0.6, 2), (6., 2.64, 1.2, 1), (7., 0., 2.8, 0),
        (8., 1., 0.6, 7), (8., 1.64, 0.4, 7), (8., 2., 1.6, 9), (9., 0., 0.6, 8), (9., 0.64, 1.6, 7), (9., 3., 0.8, 5),
        (10., 0., 1.6, 5), (10., 2., 0.6, 4), (10., 2.64, 1.2, 3), (11., 0., 2.6, 2),
        (12., 0., 0.6, 1), (12., 0.64, 0.4, 2), (12., 1., 1.4, 3), (12., 2.64, 1.0, 5), (13., 0., 1.6, 4), (13., 2., 1.6, 3),
        (14., 0., 0.6, 2), (14., 0.64, 0.4, 1), (14., 1., 1.6, 1), (14., 3., 0.6, -1), (15., 0., 2.8, 0),
    ];
    for (bar, beat, long, step) in song {
        t.reed(bar * 4.0 + beat, *long, hz(392.0, &MIXOLYDIAN, *step), 0.34, 0.2);
    }
    t.done(0.22, -14.0)
}
pub fn rig_fight() -> Wave {
    let mut t = Tape::new(64.0, SHUFFLE);
    for (bar, chord) in ROAD.into_iter().enumerate() {
        let start = bar as f32 * 4.0;
        // Oil drums, an anvil, and a riff of reeds in the cellar.
        for (at, strong) in [(0.0, 1.0), (1.64, 0.6), (2.0, 0.9), (2.64, 0.5), (3.64, 0.7)] {
            t.drum(start + at, 56.0, 0.34, strong * 0.8, -0.1);
        }
        for at in [1.0, 3.0] {
            t.metal(start + at, 640.0, 0.5, 0.26, 0.3);
            t.drum(start + at, 176.0, 0.16, 0.45, 0.2);
        }
        for half in 0..8 {
            t.chain(start + swing(half), 0.3, -0.45);
            t.metal(start + swing(half), if half % 4 == 2 { 2400.0 } else { 3100.0 }, 0.07, 0.07, 0.5);
        }
        let root = chord - 7;
        for (half, step) in [(0, 0), (1, 0), (2, 7), (3, 0), (4, 6), (5, 0), (6, 4), (7, 6)] {
            let low = hz(98.0, &MIXOLYDIAN, root + step);
            t.reed(start + swing(half), if half % 2 == 0 { 0.5 } else { 0.28 }, low, 0.3, -0.25);
            t.strings(start + swing(half), if half % 2 == 0 { 0.55 } else { 0.3 }, low, 0.3, 0.3, 900.0);
        }
        // Horns call over it, every other line.
        if bar % 4 == 0 {
            for (at, long, step) in [(0.0, 0.6, 0), (0.64, 1.2, 4), (2.0, 0.6, 5), (2.64, 0.5, 4), (3.3, 1.6, 2)] {
                let tone = if bar % 8 == 0 { step } else { step + 2 };
                t.tuba(start + at, long, hz(196.0, &MIXOLYDIAN, tone), 0.42);
                t.tuba(start + at, long, hz(392.0, &MIXOLYDIAN, tone), 0.26);
            }
        }
    }
    t.done(0.18, -12.5)
}

// ---- Brine: E phrygian, seven quavers, 16 bars; slow as breathing ----
const QUAVER: f32 = 0.36;
const DEEP: [i32; 16] = [0, 0, 1, 0, 5, 5, 1, 0, 3, 3, 2, 1, 5, 6, 1, 0];
pub fn brine_calm() -> Wave {
    let mut t = Tape::new(112.0, QUAVER);
    let e = 82.4;
    for (bar, root) in DEEP.into_iter().enumerate() {
        let start = bar as f32 * 7.0;
        if bar % 2 == 0 {
            t.surf(start, 13.0, 0.16, if bar % 4 == 0 { -0.6 } else { 0.6 });
        }
        // Low horns: root and fifth, breathing over the bar line.
        // The octave below is felt more than heard: small loudspeakers have nothing down there.
        t.deep_horn(start, 8.0, hz(e, &PHRYGIAN, root - 7), 0.2, -0.1);
        t.deep_horn(start, 8.0, hz(e, &PHRYGIAN, root), 0.26, -0.1);
        t.deep_horn(start + 3.0, 6.5, hz(e, &PHRYGIAN, root - 3), 0.26, 0.3);
        t.deep_horn(start + 0.5, 7.5, hz(e, &PHRYGIAN, root + 2), 0.17, -0.4);
        // Drops: two, two, three.
        #[rustfmt::skip]
        let drops: &[(f32, i32)] = match bar % 4 {
            0 => &[(0., 0), (2., 4), (4., 2)],
            1 => &[(1., 7), (2., 4), (4., 5), (5.5, 4)],
            2 => &[(0., 2), (2., 0), (4., 4), (6., 7)],
            _ => &[(2., 5), (4., 1)],
        };
        for (i, (at, step)) in drops.iter().enumerate() {
            t.drop(start + at, hz(e * 8.0, &PHRYGIAN, root + step), 0.13, if (bar + i) % 2 == 0 { 0.7 } else { -0.7 });
        }
        for at in [0.0, 4.0] {
            t.drum(start + at, 58.0, 0.5, 0.28, 0.0);
        }
    }
    // The tune as whales sing it: from tone to tone, with long rests.
    #[rustfmt::skip]
    let song = [
        (7., 5., 0, 4), (13., 6., 5, 4), (21., 6., 4, 2), (35., 5., 4, 7), (41., 7., 7, 5), (50., 5., 4, 1),
        (63., 6., 3, 7), (70., 7., 7, 6), (78., 5., 5, 4), (91., 5., 4, 5), (97., 6., 6, 3), (104., 6., 1, 0),
    ];
    for (i, (at, long, from, to)) in song.into_iter().enumerate() {
        t.whale(at, long, hz(e * 4.0, &PHRYGIAN, from), hz(e * 4.0, &PHRYGIAN, to), 0.17, if i % 2 == 0 { 0.4 } else { -0.4 });
    }
    t.done(0.6, -14.5)
}
pub fn brine_fight() -> Wave {
    let mut t = Tape::new(112.0, QUAVER);
    let e = 82.4;
    for (bar, root) in DEEP.into_iter().enumerate() {
        let start = bar as f32 * 7.0;
        // Skins: two, two, three, and a run into every fourth bar.
        for (at, strong, low) in
            [(0.0, 1.0, 50.0), (1.0, 0.4, 74.0), (2.0, 0.85, 56.0), (3.0, 0.4, 74.0), (4.0, 1.0, 50.0), (5.0, 0.5, 66.0), (6.0, 0.65, 74.0)]
        {
            t.drum(start + at, low, 0.42, strong * 0.8, if low > 60.0 { 0.4 } else { -0.1 });
        }
        if bar % 4 == 3 {
            for i in 0..4 {
                t.drum(start + 5.0 + 0.5 * i as f32, 110.0 - 12.0 * i as f32, 0.2, 0.5, 0.6 - 0.4 * i as f32);
            }
        }
        for half in 0..14 {
            if [0, 3, 4, 7, 8, 10, 11, 13].contains(&half) {
                t.knock(
                    start + 0.5 * half as f32,
                    if half % 4 == 0 { 1300.0 } else { 1750.0 },
                    0.16,
                    if half % 2 == 0 { 0.6 } else { -0.6 },
                );
            }
        }
        for (i, step) in [0, 0, 7, 0, 1, 0, 4].into_iter().enumerate() {
            t.strings(start + i as f32, 0.8, hz(e, &PHRYGIAN, root - 7 + step), 0.46, -0.2, 620.0);
        }
        t.deep_horn(start, 2.2, hz(e * 2.0, &PHRYGIAN, root), 0.42, 0.3);
        if bar % 2 == 1 {
            t.deep_horn(start + 4.0, 3.0, hz(e * 2.0, &PHRYGIAN, root + 4), 0.42, 0.3);
            t.deep_horn(start + 4.0, 3.0, hz(e * 2.0, &PHRYGIAN, root + 1), 0.3, -0.3);
        }
        if bar % 8 == 6 {
            t.whale(start, 9.0, hz(e * 4.0, &PHRYGIAN, 0), hz(e * 8.0, &PHRYGIAN, 1), 0.2, 0.0);
        }
    }
    t.done(0.4, -12.5)
}

// ---- Vitrine: F lydian, 104 beats, 16 bars of four; arpeggios of glass ----
const LIGHT: f32 = 60.0 / 104.0;
const WINDOW: [i32; 16] = [0, 0, 1, 1, 5, 5, 4, 1, 0, 0, 2, 2, 5, 1, 3, 4];
pub fn vit_calm() -> Wave {
    let mut t = Tape::new(64.0, LIGHT);
    let f = 174.6;
    for bar in 0..16 {
        let start = bar as f32 * 4.0;
        let root = WINDOW[bar] - if WINDOW[bar] > 3 { 7 } else { 0 };
        if bar % 2 == 0 || WINDOW[bar] != WINDOW[bar - 1] {
            let beats = if bar % 2 == 0 && WINDOW[bar] == WINDOW[bar + 1] { 9.5 } else { 5.0 };
            t.bowl(start, beats, hz(f * 0.5, &LYDIAN, root), 0.4, 0.0);
            t.bowl(start + 0.5, beats, hz(f, &LYDIAN, root + 4), 0.2, -0.5);
            t.bowl(start + 1.0, beats - 0.5, hz(f * 2.0, &LYDIAN, root + 2), 0.12, 0.5);
        }
        // Up like steps of light, and back; it leaves out what one expects.
        let steps = [0, 4, 7, 9, 11, 9, 7, 4];
        for (i, step) in steps.into_iter().enumerate() {
            if (bar * 3 + i) % 11 == 7 {
                continue;
            }
            let strong = if i == 0 { 0.2 } else { 0.13 };
            t.glass(start + 0.5 * i as f32, hz(f * 2.0, &LYDIAN, root + step), 1.3, strong, 0.65 * (i as f32 * 0.8 + bar as f32).sin());
        }
    }
    #[rustfmt::skip]
    let song = [
        (0., 1.8, 7), (2., 1.8, 11), (4., 0.9, 12), (5., 2.8, 11), (8., 1.8, 9), (10., 3.6, 8), (16., 1.8, 9), (18., 1.8, 11),
        (20., 3.6, 12), (24., 1.8, 11), (26., 1.8, 9), (28., 3.6, 8), (32., 1.8, 7), (34., 1.8, 11), (36., 0.9, 12), (37., 2.8, 14),
        (40., 1.8, 13), (42., 3.6, 11), (48., 1.8, 12), (50., 1.8, 9), (52., 3.6, 8), (56., 1.8, 10), (58., 1.8, 9), (60., 3.4, 11),
    ];
    for (at, beats, step) in song {
        t.bowl(at, beats + 1.0, hz(f * 2.0, &LYDIAN, step - 7), 0.2, 0.15);
        t.glass(at, hz(f * 4.0, &LYDIAN, step - 7), 1.0, 0.09, 0.15);
    }
    t.done(0.55, -14.5)
}
pub fn vit_fight() -> Wave {
    let mut t = Tape::new(64.0, LIGHT);
    let f = 174.6;
    for bar in 0..16 {
        let start = bar as f32 * 4.0;
        let root = WINDOW[bar] - if WINDOW[bar] > 3 { 7 } else { 0 };
        // Semiquavers in threes over four: they never stand still.
        for i in 0..16 {
            let step = [0, 4, 7, 2, 7, 11][(i + bar * 4) % 6];
            let strong = if i % 3 == 0 { 0.2 } else { 0.12 };
            t.glass(start + 0.25 * i as f32, hz(f * 2.0, &LYDIAN, root + step), 0.42, strong, if i % 2 == 0 { 0.6 } else { -0.6 });
        }
        for (at, strong) in [(0.0, 1.0), (0.75, 0.5), (1.5, 0.8), (2.5, 0.9), (3.0, 0.5), (3.5, 0.6)] {
            t.drum(start + at, 62.0, 0.36, strong * 0.72, 0.0);
            t.strings(start + at, 0.55, hz(f * 0.5, &LYDIAN, root), strong * 0.42, 0.0, 800.0);
        }
        for at in [1.0, 3.0] {
            // Panes struck with a knuckle.
            t.glass(start + at, 2349.0, 0.2, 0.16, 0.3);
            t.drum(start + at, 220.0, 0.12, 0.34, 0.3);
        }
        for i in 0..8 {
            t.chain(start + 0.5 * i as f32 + 0.25, 0.14, 0.4);
        }
        for step in [0, 4, 9] {
            t.strings(start, 3.9, hz(f, &LYDIAN, root + step), 0.13, if step == 4 { -0.6 } else { 0.6 }, 1700.0);
        }
        if bar % 4 == 0 {
            for (at, beats, step) in [(0.0, 1.2, 7), (1.0, 1.2, 11), (2.0, 0.8, 12), (2.5, 1.8, 11), (4.0, 1.5, 9), (5.0, 3.0, 8)] {
                t.strings(start + at, beats, hz(f * 2.0, &LYDIAN, step - 7), 0.24, 0.1, 2400.0);
                t.bowl(start + at, beats + 0.5, hz(f * 2.0, &LYDIAN, step), 0.16, 0.1);
            }
        }
    }
    t.done(0.35, -12.5)
}

// ---- the start screen: evening on the shore, three slow beats, G mixolydian; all three peoples are heard, one after another ----
pub fn title() -> Wave {
    let mut t = Tape::new(72.0, 60.0 / 74.0);
    let g = 98.0;
    let roots = [0, 0, 3, 0, 4, 3, 6, 0, 0, 5, 3, 3, 6, 1, 4, 0, 5, 3, 6, 0, 5, 3, 0, 0];
    for (bar, root) in roots.into_iter().enumerate() {
        let start = bar as f32 * 3.0;
        let low = root - if root > 3 { 7 } else { 0 };
        t.deep_horn(start, 3.6, hz(g * 0.5, &MIXOLYDIAN, low), 0.15, -0.1);
        t.deep_horn(start, 3.6, hz(g, &MIXOLYDIAN, low), 0.2, -0.1);
        t.deep_horn(start + 0.5, 3.2, hz(g, &MIXOLYDIAN, low + 4), 0.2, 0.3);
        if bar % 3 == 0 {
            t.surf(start, 8.5, 0.15, if bar % 2 == 0 { -0.5 } else { 0.5 });
        }
        for (i, step) in [0, 2, 4].into_iter().enumerate() {
            t.glass(
                start + i as f32,
                hz(g * 4.0, &MIXOLYDIAN, low + step + if bar % 2 == 0 { 0 } else { 2 }),
                1.8,
                0.1,
                0.6 - 0.6 * i as f32,
            );
        }
        if bar >= 8 {
            for beat in [1.0, 2.0] {
                for step in [0, 2, 4] {
                    t.reed(start + beat, 0.3, hz(g * 2.0, &MIXOLYDIAN, low + step), 0.055, -0.35);
                }
            }
            t.metal(start + 2.0, 1500.0, 0.2, 0.035, 0.5);
        }
    }
    #[rustfmt::skip]
    let song: [(f32, f32, i32); 34] = [
        (0., 1., 0), (1., 2., 4), (3., 1., 5), (4., 1.8, 4), (6., 2., 2), (8., 3.4, 1), (12., 1., 1), (13., 2., 2), (15., 2., 3), (17., 1., 2),
        (18., 1., 1), (19., 4., 0), (24., 1., 0), (25., 2., 4), (27., 1., 5), (28., 1.8, 7), (30., 2., 5), (32., 3., 4), (36., 1., 6), (37., 1., 5),
        (38., 1., 4), (39., 2.8, 3), (42., 1., 1), (43., 1., 2), (44., 4., 0), (48., 1.8, 7), (50., 1., 5), (51., 2.6, 5), (54., 1., 4), (55., 1.8, 3),
        (57., 2.8, 2), (60., 1., 1), (61., 1.8, 2), (63., 6., 0),
    ];
    for (i, (at, beats, step)) in song.into_iter().enumerate() {
        let tone = hz(g * 4.0, &MIXOLYDIAN, step);
        match i {
            // First the bowls, then the accordion with them.
            0..12 => t.bowl(at, beats + 0.8, tone, 0.3, 0.1),
            12..25 => t.reed(at, beats, tone, 0.15, 0.15),
            _ => {
                t.reed(at, beats, tone, 0.12, 0.2);
                t.bowl(at, beats + 0.8, tone * 2.0, 0.12, -0.2);
            }
        }
    }
    t.whale(20.0, 6.0, hz(g * 2.0, &MIXOLYDIAN, 0), hz(g * 2.0, &MIXOLYDIAN, 4), 0.13, -0.5);
    t.whale(45.0, 5.0, hz(g * 2.0, &MIXOLYDIAN, 4), hz(g * 2.0, &MIXOLYDIAN, 2), 0.13, 0.5);
    t.done(0.55, -13.5)
}

/// Wind and small waves under everything; goes round. Louder when the tide is in.
pub fn shore() -> Wave {
    let mut t = Tape::new(24.0, 1.0);
    for (at, beats, strong, pan) in
        [(0.0, 7.0, 0.8, -0.5), (4.5, 6.0, 0.6, 0.6), (9.0, 8.0, 0.9, 0.1), (14.0, 6.0, 0.7, -0.7), (18.5, 7.5, 0.8, 0.5)]
    {
        t.surf(at, beats, strong, pan);
    }
    for (i, at) in [2.5, 7.5, 12.5, 17.0, 22.0].into_iter().enumerate() {
        t.drop(at, 700.0 + 130.0 * i as f32, 0.02, if i % 2 == 0 { 0.6 } else { -0.6 });
    }
    t.done(0.2, -18.0)
}
