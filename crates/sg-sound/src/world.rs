//! What happens on the shore: buildings, harvest, the tide, and the own rule of each people.

use crate::{dsp::*, voices::Side, weapons};

/// A building site is laid out.
pub fn placed(side: Side, take: u32) -> Wave {
    match side {
        Side::Rig => all(&[
            (0.0, 0.6, steam(800 + take, 0.5, 1900.0)),
            (0.0, 0.7, iron(240.0, 0.6)),
            (0.22, 0.9, thump(0.25, 150.0, 60.0, 15.0)),
            (0.24, 0.5, iron(700.0, 0.2)),
        ]),
        Side::Brine => all(&[
            (0.0, 0.8, puff(805 + take, 0.3, 420.0, 900.0, 1.8, 10.0)),
            (0.05, 1.0, bubbles(806 + take, 0.5, 16, 130.0, 620.0)),
            (0.0, 0.6, thump(0.3, 120.0, 60.0, 12.0)),
        ]),
        Side::Vit => {
            room(&all(&[(0.0, 0.6, shards(810 + take, 0.5, 9, 1100.0, 3600.0)), (0.1, 0.7, bowl(440.0, 0.8, 0.12))]), RATE, 0.3, 0.3)
        }
    }
}
pub fn torn(_: u32) -> Wave {
    all(&[
        (0.0, 0.8, thump(0.4, 140.0, 50.0, 10.0)),
        (0.0, 1.0, grit(815, 0.9, 40.0, 300.0, 1900.0)),
        (0.1, 0.4, iron(300.0, 0.6)),
        (0.3, 0.35, iron(410.0, 0.5)),
    ])
}
/// At the salt: a crane and a crunch, a reef that sips, a beam that burns it off.
pub fn harvest(side: Side, take: u32) -> Wave {
    let k = 1.0 + 0.08 * take as f32;
    match side {
        Side::Rig => all(&[
            (0.0, 0.7, grit(820 + take, 0.3, 50.0, 1600.0, 5200.0)),
            (0.0, 0.7, thump(0.1, 220.0 * k, 100.0, 34.0)),
            (0.0, 0.25, glass(2300.0 * k, 0.2)),
            (0.12, 0.35, glide(0.3, 150.0 * k, 210.0 * k, &[(1.0, 1.0), (2.0, 0.6), (3.0, 0.5), (5.0, 0.3)], |t| swell(t, 0.3, 0.05, 0.1))),
        ]),
        Side::Brine => all(&[
            (0.0, 0.9, bubbles(830 + take, 0.5, 9, 300.0, 1000.0)),
            (0.0, 0.5, steam(831 + take, 0.45, 700.0)),
            (0.2, 0.3, grit(832 + take, 0.2, 40.0, 2000.0, 5000.0)),
        ]),
        Side::Vit => {
            let hum = glide(0.6, 740.0 * k, 780.0 * k, &[(1.0, 1.0), (2.005, 0.4), (3.02, 0.2)], |t| {
                swell(t, 0.6, 0.15, 0.3) * (1.0 + 0.3 * sine(37.0, t))
            });
            all(&[(0.0, 0.35, hum), (0.05, 0.9, steam(840 + take, 0.5, 5200.0)), (0.05, 0.8, grit(841 + take, 0.45, 50.0, 2600.0, 7000.0))])
        }
    }
}
/// A load comes home.
pub fn brought(side: Side, take: u32) -> Wave {
    let hz = [1046.5, 1174.7, 1318.5][take as usize % 3];
    match side {
        Side::Rig => {
            all(&[(0.0, 0.7, grit(850 + take, 0.35, 70.0, 1800.0, 5600.0)), (0.0, 0.5, iron(480.0, 0.25)), (0.05, 0.25, glass(hz, 0.3))])
        }
        Side::Brine => all(&[
            (0.0, 0.7, bubble(hz * 0.5, 0.12)),
            (0.06, 0.6, bubble(hz * 0.75, 0.1)),
            (0.0, 0.4, grit(853 + take, 0.2, 60.0, 1800.0, 5000.0)),
        ]),
        Side::Vit => {
            all(&[(0.0, 0.6, glass(hz * 1.5, 0.3)), (0.05, 0.5, glass(hz * 2.0, 0.3)), (0.0, 0.3, steam(856 + take, 0.2, 6000.0))])
        }
    }
}
/// A pump that nods, a bloom that breathes, a coil that drips: Glow.
pub fn glow(side: Side, take: u32) -> Wave {
    let base = glide(0.7, 196.0, 294.0, &[(1.0, 1.0), (1.5, 0.6), (3.0, 0.2)], |t| swell(t, 0.7, 0.3, 0.3));
    let own = match side {
        Side::Rig => all(&[(0.0, 0.8, steam(860 + take, 0.4, 1800.0)), (0.3, 0.6, iron(330.0, 0.3))]),
        Side::Brine => bubbles(863 + take, 0.6, 12, 180.0, 700.0),
        Side::Vit => all(&[(0.0, 0.6, glass(1568.0, 0.4)), (0.25, 0.5, glass(2093.0, 0.4))]),
    };
    all(&[(0.0, 0.5, base), (0.0, 0.9, own)])
}
/// A building at work.
pub fn busy(side: Side, take: u32) -> Wave {
    let k = 1.0 + 0.09 * take as f32;
    match side {
        Side::Rig => all(&[
            (0.0, 0.8, iron(880.0 * k, 0.35)),
            (0.0, 0.7, thump(0.12, 250.0, 110.0, 30.0)),
            (0.24, 0.6, iron(880.0 * k, 0.3)),
            (0.36, 0.3, steam(870 + take, 0.3, 2600.0)),
        ]),
        Side::Brine => all(&[
            (0.0, 0.7, glide(0.8, 74.0 * k, 98.0 * k, &[(1.0, 1.0), (2.0, 0.7), (3.0, 0.4), (4.0, 0.2)], |t| swell(t, 0.8, 0.25, 0.4))),
            (0.1, 0.8, bubbles(873 + take, 0.6, 11, 200.0, 800.0)),
        ]),
        Side::Vit => room(
            &all(&[(0.0, 0.7, bowl(523.3 * k, 0.9, 0.2)), (0.2, 0.3, glass(1568.0 * k, 0.4)), (0.5, 0.3, glass(2093.0 * k, 0.4))]),
            RATE,
            0.3,
            0.3,
        ),
    }
}
/// A field is worked out.
pub fn empty(_: u32) -> Wave {
    all(&[
        (0.0, 0.8, shards(880, 0.4, 9, 1200.0, 3600.0)),
        (0.0, 0.8, grit(881, 0.7, 44.0, 700.0, 3600.0)),
        (0.0, 0.5, thump(0.2, 140.0, 70.0, 18.0)),
    ])
}

// ---- the sea ----
fn surf(seed: u32, long: f32, rise: f32, low: f32, high: f32) -> Wave {
    let (mut dice, mut f, mut g) = (Chance::new(seed), Filter::new(RATE), Filter::new(RATE));
    make(long, |t| {
        let wave = swell(t, long, rise, long - rise);
        let n = dice.noise();
        (f.step(n, low + (high - low) * wave, 0.7).low * 1.3 + g.step(n, 5200.0, 0.6).band * 0.25 * wave * wave) * wave
    })
}
/// The deep swell: a tone from below that one feels, a call from far out, then the water.
pub fn tide_in(_: u32) -> Wave {
    let call = |hz: f32, long: f32| {
        glide(long, hz, hz * 1.498, &[(1.0, 1.0), (2.0, 0.8), (3.0, 0.5), (4.0, 0.28), (5.0, 0.14)], |t| {
            swell(t, long, long * 0.45, long * 0.45) * (1.0 + 0.12 * sine(5.0, t))
        })
    };
    let out = all(&[
        (0.0, 0.55, warm(call(49.0, 4.6), 1.8)),
        (0.5, 0.4, call(98.0, 3.6)),
        (0.9, 0.22, call(147.0, 3.0)),
        (0.4, 1.5, surf(890, 4.8, 2.8, 160.0, 1500.0)),
        (2.4, 0.5, bubbles(891, 2.0, 26, 160.0, 900.0)),
    ]);
    room(&out, RATE, 0.5, 1.0)
}
/// It runs off the sand: brightness falls, pebbles roll after it.
pub fn tide_out(_: u32) -> Wave {
    let sigh = glide(3.2, 147.0, 98.0, &[(1.0, 1.0), (2.0, 0.5), (3.0, 0.2)], |t| swell(t, 3.2, 0.7, 2.2));
    let out = all(&[
        (0.0, 0.35, sigh),
        (0.0, 1.5, surf(895, 3.8, 0.7, 200.0, 2200.0)),
        (0.8, 0.6, grit(896, 2.2, 36.0, 900.0, 3000.0)),
        (1.4, 0.4, bubbles(897, 1.6, 14, 400.0, 1600.0)),
    ]);
    room(&out, RATE, 0.35, 0.6)
}

// ---- Rigfolk ----
/// Folding up, or unfolding.
pub fn pack(open: bool, take: u32) -> Wave {
    let mut out = steam(900 + take, 0.5, if open { 3000.0 } else { 2000.0 });
    for i in 0..5 {
        let step = if open { i } else { 4 - i } as f32;
        lay(&mut out, &iron(330.0 * (1.0 + 0.16 * step), 0.25), 0.13 * i as f32, 0.5);
        lay(&mut out, &thump(0.1, 200.0, 90.0, 32.0), 0.13 * i as f32, 0.5);
    }
    lay(&mut out, &thump(0.3, 130.0, 52.0, 13.0), 0.68, 0.9);
    lay(&mut out, &iron(210.0, 0.5), 0.68, 0.5);
    out
}
/// The crew jumps out.
pub fn bail(_: u32) -> Wave {
    all(&[
        (0.0, 0.7, iron(410.0, 0.3)),
        (0.12, 0.7, thump(0.12, 180.0, 90.0, 30.0)),
        (0.2, 0.8, crate::voices::answer(crate::voices::Throat::Hum, 0, crate::voices::Mood::Angry, 0)),
        (0.3, 0.6, thump(0.12, 170.0, 85.0, 30.0)),
    ])
}
/// What is left after the fall comes to rest: the hull groans, sinks into the sand, one last plate drops, steam goes out.
/// Begins late, so that the fall itself is heard first.
pub fn wrecked(take: u32) -> Wave {
    let k = 1.0 + 0.1 * take as f32;
    let groan = glide(0.8, 150.0 * k, 88.0 * k, &[(1.0, 1.0), (2.0, 0.7), (3.0, 0.6), (5.0, 0.4), (7.0, 0.25)], |t| {
        swell(t, 0.8, 0.12, 0.4) * (1.0 + 0.5 * sine(13.0 * k, t))
    });
    all(&[
        (0.4, 0.6, groan),
        (0.5, 0.6, grit(916 + take, 0.9, 45.0, 300.0, 1700.0)),
        (1.15, 0.8, thump(0.25, 130.0, 60.0, 16.0)),
        (1.15, 0.4, iron(260.0 * k, 0.6)),
        (1.25, 0.35, steam(926 + take, 0.8, 2200.0)),
    ])
}
/// An engine that has lain in the sand: cranked three times, coughs, catches, hoots.
pub fn restart(_: u32) -> Wave {
    let mut out = Wave::new();
    for i in 0..3 {
        let at = 0.26 * i as f32;
        lay(
            &mut out,
            &glide(0.22, 70.0, 105.0, &[(1.0, 1.0), (2.0, 0.7), (3.0, 0.6), (5.0, 0.4), (7.0, 0.3)], |t| {
                swell(t, 0.22, 0.03, 0.1) * (1.0 + 0.6 * sine(24.0, t))
            }),
            at,
            0.6,
        );
        lay(&mut out, &iron(620.0 + 40.0 * i as f32, 0.12), at, 0.25);
    }
    lay(&mut out, &weapons::shoot(weapons::Gun::Flak, 1), 0.8, 0.5);
    // Faster and faster until it runs.
    let (mut turn, mut dice, mut f) = (0.0f32, Chance::new(910), Filter::new(RATE));
    let run = make(1.3, |t| {
        turn = (turn + (9.0 + 22.0 * (t / 0.9).min(1.0)) / RATE as f32).fract();
        let push = (1.0 - turn).powi(5);
        (f.step(dice.noise() * push, 330.0, 1.5).band * 1.6 + 0.6 * push * sine(82.0, t)) * swell(t, 1.3, 0.05, 0.4)
    });
    lay(&mut out, &run, 0.95, 1.3);
    lay(&mut out, &brass(293.7, 0.12, 0.2), 1.6, 0.45);
    lay(&mut out, &brass(392.0, 0.3, 0.2), 1.75, 0.5);
    out
}
/// Overtime: the Bosun's whistle, and steam.
pub fn whistle(_: u32) -> Wave {
    let pipe = |from: f32, to: f32, long: f32| {
        glide(long, from, to, &[(1.0, 1.0), (2.0, 0.2), (3.0, 0.1)], |t| swell(t, long, 0.02, 0.06) * (1.0 + 0.3 * sine(28.0, t)))
    };
    all(&[
        (0.0, 0.5, pipe(1500.0, 2100.0, 0.16)),
        (0.18, 0.5, pipe(1500.0, 2300.0, 0.4)),
        (0.0, 0.5, steam(915, 0.7, 3200.0)),
        (0.2, 0.5, brass(220.0, 0.4, 0.3)),
    ])
}
/// The signal rocket.
pub fn rocket(_: u32) -> Wave {
    let up = glide(0.7, 500.0, 1700.0, &[(1.0, 1.0), (2.0, 0.2)], |t| swell(t, 0.7, 0.05, 0.3) * (1.0 + 0.4 * sine(45.0, t)));
    all(&[
        (0.0, 0.25, up),
        (0.0, 0.8, steam(920, 0.7, 2600.0)),
        (0.7, 0.9, puff(921, 0.4, 1800.0, 400.0, 0.7, 11.0)),
        (0.75, 0.6, grit(922, 0.9, 40.0, 2500.0, 6500.0)),
    ])
}
/// The hook and its chain.
pub fn hook(_: u32) -> Wave {
    let mut out = whoosh(925, 0.3, 300.0, 1500.0);
    for i in 0..12 {
        lay(&mut out, &iron(1300.0 + 130.0 * (i % 4) as f32, 0.08), 0.04 * i as f32, 0.4);
    }
    lay(&mut out, &iron(360.0, 0.5), 0.5, 0.8);
    lay(&mut out, &thump(0.15, 200.0, 80.0, 24.0), 0.5, 0.8);
    out
}
/// Legs down, tower up; shell shut; panes open. And the way back.
pub fn set_up(side: Side, on: bool, _: u32) -> Wave {
    let k = if on { 1.0 } else { 1.26 };
    match side {
        Side::Rig => {
            let ram = glide(
                0.6,
                if on { 90.0 } else { 140.0 },
                if on { 160.0 } else { 80.0 },
                &[(1.0, 1.0), (2.0, 0.7), (3.0, 0.5), (4.0, 0.3)],
                |t| swell(t, 0.6, 0.05, 0.1),
            );
            let mut out = all(&[(0.0, 0.5, ram), (0.0, 0.5, steam(930, 0.6, 2200.0))]);
            for i in 0..4 {
                lay(&mut out, &thump(0.16, 170.0 * k, 66.0, 22.0), 0.5 + 0.06 * i as f32, 0.7);
            }
            lay(&mut out, &iron(260.0 * k, 0.5), 0.6, 0.6);
            out
        }
        Side::Brine => all(&[
            (0.0, 0.9, puff(935, 0.4, if on { 1200.0 } else { 400.0 }, if on { 350.0 } else { 1300.0 }, 1.6, 6.0)),
            (0.0, 0.8, bubbles(936, 0.5, 14, 160.0 * k, 640.0 * k)),
            (0.35, 0.8, thump(0.2, 190.0 * k, 70.0, 18.0)),
        ]),
        Side::Vit => {
            let tones = if on { [0.0, 7.0, 12.0, 16.0] } else { [16.0, 12.0, 7.0, 0.0] };
            let mut out = Wave::new();
            for (i, tone) in tones.into_iter().enumerate() {
                lay(&mut out, &bowl(246.9 * 2f32.powf(tone / 12.0), 0.9, 0.06), 0.09 * i as f32, 0.6);
            }
            lay(&mut out, &shards(938, 0.3, 6, 1800.0, 4200.0), 0.0, 0.3);
            room(&out, RATE, 0.4, 0.5)
        }
    }
}

// ---- Brine ----
/// All eggs of a pool open together.
pub fn hatch(_: u32) -> Wave {
    let mut out = bubbles(940, 0.9, 30, 220.0, 1100.0);
    let mut dice = Chance::new(941);
    for i in 0..6 {
        let at = dice.between(0.05, 0.75);
        lay(&mut out, &puff(942 + i, 0.05, 1500.0, 700.0, 1.4, 60.0), at, 0.8);
        let hz = dice.between(700.0, 1200.0);
        lay(&mut out, &glide(0.12, hz, hz * 1.5, &[(1.0, 1.0), (2.0, 0.3)], |t| swell(t, 0.12, 0.02, 0.07)), at + 0.06, 0.3);
    }
    room(&out, RATE, 0.3, 0.4)
}
/// The old shell cracks, gives way, and somebody larger breathes in.
pub fn moult(take: u32) -> Wave {
    let k = 1.0 - 0.14 * take as f32;
    let mut out = grit(950 + take, 0.45, 34.0, 900.0, 3000.0);
    for i in 0..5 {
        lay(&mut out, &body(0.08, &[(700.0 * k + 90.0 * i as f32, 1.0, 50.0), (1700.0 * k, 0.5, 70.0)]), 0.08 * i as f32, 0.6);
    }
    lay(&mut out, &puff(951 + take, 0.16, 500.0, 1300.0, 1.4, 20.0), 0.45, 0.8);
    let call = glide(0.8, 130.0 * k, 260.0 * k, &[(1.0, 1.0), (2.0, 0.6), (3.0, 0.4), (4.0, 0.2)], |t| swell(t, 0.8, 0.2, 0.45));
    lay(&mut out, &call, 0.5, 0.7);
    lay(&mut out, &bubbles(952 + take, 0.5, 10, 300.0, 1000.0), 0.55, 0.5);
    room(&out, RATE, 0.35, 0.4)
}
pub fn ink(_: u32) -> Wave {
    all(&[
        (0.0, 1.0, puff(960, 0.5, 1100.0, 260.0, 1.2, 7.0)),
        (0.0, 0.8, bubbles(961, 0.7, 18, 110.0, 480.0)),
        (0.1, 0.5, steam(962, 0.7, 700.0)),
    ])
}
pub fn grab(_: u32) -> Wave {
    let mut out = whoosh(965, 0.18, 300.0, 1300.0);
    for i in 0..5 {
        lay(&mut out, &bubble(260.0 + 70.0 * i as f32, 0.08), 0.12 + 0.05 * i as f32, 0.8);
    }
    lay(&mut out, &glide(0.4, 160.0, 95.0, &[(1.0, 1.0), (2.0, 0.6), (3.0, 0.4)], |t| swell(t, 0.4, 0.05, 0.2)), 0.15, 0.6);
    out
}
/// Swallowed whole.
pub fn gulp(_: u32) -> Wave {
    let throat = glide(0.35, 150.0, 60.0, &[(1.0, 1.0), (2.0, 0.7), (3.0, 0.4)], |t| swell(t, 0.35, 0.03, 0.15));
    room(
        &all(&[
            (0.0, 0.9, whoosh(970, 0.4, 200.0, 900.0)),
            (0.35, 1.0, throat),
            (0.42, 0.9, bubble(120.0, 0.3)),
            (0.75, 0.6, bubbles(971, 0.5, 8, 90.0, 300.0)),
        ]),
        RATE,
        0.4,
        0.5,
    )
}
/// The Moon Altar calls the sea.
pub fn conch(_: u32) -> Wave {
    let blow = |hz: f32, long: f32| {
        glide(long, hz * 0.96, hz, &[(1.0, 1.0), (2.0, 0.8), (3.0, 0.55), (4.0, 0.35), (5.0, 0.2), (6.0, 0.1)], |t| {
            swell(t, long, 0.2, 0.5)
        })
    };
    room(
        &all(&[
            (0.0, 0.8, blow(110.0, 1.0)),
            (0.8, 0.8, blow(164.8, 1.8)),
            (0.8, 0.5, blow(82.4, 1.8)),
            (0.8, 0.25, bowl(659.3, 1.8, 0.4)),
        ]),
        RATE,
        0.6,
        0.9,
    )
}

// ---- Vitrine ----
/// Tones of the colours: red, yellow, blue. Together they are a chord.
const COLOURS: [f32; 3] = [293.7, 370.0, 440.0];
/// How many of red, yellow and blue: the seven that can be fused.
pub const MIXES: [[u8; 3]; 7] = [[2, 0, 0], [0, 2, 0], [0, 0, 2], [1, 1, 0], [0, 1, 1], [1, 0, 1], [1, 1, 1]];
/// Shards come together out of tune, slide into each other, and ring as one.
pub fn fuse(mix: u8, _: u32) -> Wave {
    let parts = MIXES[usize::from(mix) % MIXES.len()];
    let mut out = Wave::new();
    let mut voices = Vec::new();
    for (hz, n) in COLOURS.iter().zip(parts) {
        for i in 0..n {
            voices.push(hz * if i == 0 { 1.0 } else { 1.5 });
        }
    }
    let many = 1.0 / (voices.len() as f32).sqrt();
    for (i, hz) in voices.iter().enumerate() {
        let off = [0.89, 1.122, 0.94][i % 3];
        let slide = glide(0.7, hz * off, *hz, &[(1.0, 1.0), (2.004, 0.4), (3.01, 0.15)], |t| (t / 0.7).powi(2) * swell(t, 0.7, 0.1, 0.05));
        lay(&mut out, &slide, 0.0, 0.7 * many);
        lay(&mut out, &bowl(*hz, 1.7, 0.02), 0.66, 0.8 * many);
        lay(&mut out, &bowl(hz * 2.0, 1.5, 0.05), 0.68, 0.35 * many);
        lay(&mut out, &glass(hz * 4.0, 0.9), 0.66 + 0.05 * i as f32, 0.25 * many);
    }
    // Pieces that fly in, faster and faster.
    for i in 0..9 {
        let at = 0.66 * (1.0 - (1.0 - i as f32 / 9.0).powi(2));
        lay(&mut out, &glass(1700.0 + 260.0 * i as f32, 0.1), at, 0.16);
    }
    if mix == 6 {
        lay(&mut out, &bowl(COLOURS[0] * 0.5, 2.2, 0.05), 0.66, 0.6);
        lay(&mut out, &warm(thump(0.6, 130.0, 50.0, 7.0), 1.8), 0.66, 0.4);
    }
    room(&out, RATE, 0.45, 0.7)
}
/// The chord goes apart again and falls.
pub fn shatter(take: u32) -> Wave {
    let mut out = weapons::fall(Side::Vit, 1, take);
    for (i, hz) in COLOURS.iter().enumerate() {
        let long = 0.6 + 0.1 * i as f32;
        lay(&mut out, &glide(long, hz * 2.0, hz * (1.5 - 0.3 * i as f32), &[(1.0, 1.0), (2.0, 0.3)], |t| fade(t, 5.0)), 0.02, 0.3);
    }
    lay(&mut out, &shards(980 + take, 0.8, 16, 1400.0, 5600.0), 0.03, 0.6);
    room(&out, RATE, 0.4, 0.5)
}
/// All light turns: to the Kiln (warm), the Ward (round and high), the Edge (sharp).
pub fn focus(on: u8, _: u32) -> Wave {
    let tones: [f32; 3] = [[220.0, 277.2, 329.6], [329.6, 493.9, 659.3], [440.0, 622.3, 880.0]][usize::from(on) % 3];
    let mut out = whoosh(985, 0.9, 700.0, 4200.0).iter().map(|s| s * 0.4).collect();
    for (i, hz) in tones.into_iter().enumerate() {
        lay(&mut out, &bowl(hz, 1.4, if on == 2 { 0.04 } else { 0.25 }), 0.08 * i as f32, 0.5);
    }
    room(&out, RATE, 0.4, 0.5)
}
/// Through the mirror: here it goes in, there it comes out.
pub fn step(_: u32) -> Wave {
    let into = glide(0.25, 900.0, 2600.0, &[(1.0, 1.0), (1.5, 0.5)], |t| swell(t, 0.25, 0.18, 0.05));
    let from = glide(0.35, 2600.0, 1300.0, &[(1.0, 1.0), (1.5, 0.5)], |t| fade(t, 9.0));
    room(
        &all(&[
            (0.0, 0.5, into),
            (0.0, 0.8, whoosh(990, 0.28, 1500.0, 7000.0)),
            (0.27, 0.5, from),
            (0.27, 0.5, shards(991, 0.2, 5, 2000.0, 4600.0)),
        ]),
        RATE,
        0.4,
        0.4,
    )
}
pub fn images(_: u32) -> Wave {
    let mut out = Wave::new();
    for i in 0..10 {
        lay(&mut out, &glass(1046.5 * [1.0, 1.5, 1.26][i % 3], 0.35), 0.06 * i as f32, 0.6 - 0.05 * i as f32);
    }
    room(&all(&[(0.0, 0.7, out), (0.0, 0.4, bowl(523.3, 0.9, 0.3))]), RATE, 0.5, 0.5)
}
/// Aurora's beam goes over the field.
pub fn sweep(_: u32) -> Wave {
    let mut out = whoosh(995, 1.5, 900.0, 5200.0);
    for (i, hz) in COLOURS.iter().enumerate() {
        let shape = |t: f32| swell(t, 1.5, 0.25, 0.6) * (1.0 + 0.25 * sine(19.0 + 3.0 * i as f32, t));
        lay(&mut out, &glide(1.5, hz * 0.5, hz * 0.75, &[(1.0, 0.8), (2.0, 0.7), (3.0, 0.5), (5.0, 0.3), (8.0, 0.15)], shape), 0.0, 0.35);
    }
    lay(&mut out, &warm(thump(0.7, 120.0, 42.0, 6.0), 2.0), 0.0, 0.5);
    room(&out, RATE, 0.4, 0.6)
}
/// Something burns there.
pub fn crackle(take: u32) -> Wave {
    all(&[(0.0, 0.8, grit(998 + take, 0.7, 26.0, 1200.0, 3600.0)), (0.0, 0.6, puff(1000 + take, 0.7, 420.0, 300.0, 0.8, 2.0))])
}
