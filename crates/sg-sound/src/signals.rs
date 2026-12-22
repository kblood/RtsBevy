//! Buttons, news, alarms: what is heard everywhere, as loud wherever one looks.

use crate::{dsp::*, voices::Side};

pub fn click(_: u32) -> Wave {
    all(&[(0.0, 0.8, body(0.07, &[(720.0, 1.0, 60.0), (1430.0, 0.5, 80.0)])), (0.0, 0.4, puff(520, 0.02, 3500.0, 2500.0, 1.0, 120.0))])
}
pub fn hover(_: u32) -> Wave {
    body(0.04, &[(1050.0, 1.0, 90.0), (1580.0, 0.3, 110.0)])
}
/// A lid of brass over a shell.
pub fn open(_: u32) -> Wave {
    all(&[(0.0, 0.6, whoosh(521, 0.2, 700.0, 2600.0)), (0.1, 0.7, click(0)), (0.1, 0.25, bowl(587.3, 0.4, 0.02))])
}
pub fn close(_: u32) -> Wave {
    all(&[(0.0, 0.7, click(0)), (0.0, 0.25, bowl(440.0, 0.3, 0.01)), (0.03, 0.5, whoosh(522, 0.16, 600.0, 1700.0))])
}
pub fn refused(_: u32) -> Wave {
    all(&[(0.0, 0.8, brass(130.8, 0.13, 0.5)), (0.14, 0.9, brass(103.8, 0.2, 0.5))])
}

/// Notes at half tones above the D below the middle C, each played as this people plays.
fn play(side: Side, notes: &[(f32, f32, f32)]) -> Wave {
    let mut out = Wave::new();
    for (at, tone, long) in notes {
        let hz = 146.8 * 2f32.powf(tone / 12.0);
        match side {
            Side::Rig => {
                lay(&mut out, &brass(hz, *long, 0.08), *at, 0.6);
                lay(&mut out, &brass(hz * 2.006, *long, 0.0), at + 0.01, 0.4);
                lay(&mut out, &iron(hz * 4.0, 0.25), *at, 0.18);
            }
            Side::Brine => {
                let shape = |t: f32| swell(t, *long, 0.06, long * 0.6);
                lay(
                    &mut out,
                    &glide(*long, hz * 0.94, hz, &[(1.0, 1.0), (2.0, 0.7), (3.0, 0.45), (4.0, 0.25), (5.0, 0.12)], shape),
                    *at,
                    0.7,
                );
                lay(&mut out, &bubble(hz * 4.0, 0.12), *at, 0.35);
            }
            Side::Vit => {
                lay(&mut out, &bowl(hz * 2.0, long + 0.5, 0.03), *at, 0.6);
                lay(&mut out, &glass(hz * 4.0, long + 0.4), *at, 0.4);
            }
        }
    }
    room(&out, RATE, 0.35, 0.5)
}
/// Something is finished: up a fifth, each in its own mode.
pub fn built(side: Side, _: u32) -> Wave {
    match side {
        Side::Rig => all(&[
            (0.0, 1.0, play(side, &[(0.0, 0.0, 0.14), (0.15, 4.0, 0.14), (0.3, 7.0, 0.4)])),
            (0.0, 0.4, iron(420.0, 0.4)),
            (0.3, 0.5, iron(630.0, 0.5)),
        ]),
        Side::Brine => play(side, &[(0.0, 0.0, 0.3), (0.25, 1.0, 0.3), (0.5, 7.0, 0.8)]),
        Side::Vit => play(side, &[(0.0, 0.0, 0.2), (0.12, 6.0, 0.2), (0.24, 7.0, 0.2), (0.36, 14.0, 0.6)]),
    }
}
pub fn learnt(side: Side, _: u32) -> Wave {
    match side {
        Side::Rig => play(side, &[(0.0, 7.0, 0.12), (0.14, 7.0, 0.12), (0.28, 10.0, 0.2), (0.5, 12.0, 0.6)]),
        Side::Brine => play(side, &[(0.0, 7.0, 0.3), (0.28, 8.0, 0.3), (0.56, 12.0, 0.9)]),
        Side::Vit => play(side, &[(0.0, 7.0, 0.2), (0.1, 11.0, 0.2), (0.2, 14.0, 0.2), (0.3, 18.0, 0.7)]),
    }
}
/// A small nod: one more has come.
pub fn made(side: Side, _: u32) -> Wave {
    match side {
        Side::Rig => all(&[(0.0, 0.7, steam(530, 0.3, 2600.0)), (0.0, 0.6, iron(520.0, 0.35)), (0.1, 0.6, brass(293.7, 0.16, 0.1))]),
        Side::Brine => all(&[(0.0, 0.9, bubbles(531, 0.35, 10, 240.0, 900.0)), (0.12, 0.7, bubble(440.0, 0.22))]),
        Side::Vit => all(&[(0.0, 0.7, bowl(587.3, 0.6, 0.02)), (0.07, 0.5, glass(1174.7, 0.4))]),
    }
}
/// The camp is under attack: a ship's bell and horn, a conch, panes that are struck in haste.
pub fn alarm(side: Side, _: u32) -> Wave {
    let mut out = Wave::new();
    match side {
        Side::Rig => {
            for i in 0..5 {
                lay(&mut out, &iron(587.3, 0.6), 0.17 * i as f32, 0.6);
            }
            lay(&mut out, &brass(146.8, 0.8, 0.3), 0.0, 0.7);
            lay(&mut out, &brass(220.0, 0.8, 0.3), 0.02, 0.5);
        }
        Side::Brine => {
            for (at, k) in [(0.0, 1.0), (0.6, 1.06)] {
                let conch =
                    glide(0.6, 174.6 * k, 196.0 * k, &[(1.0, 1.0), (2.0, 0.8), (3.0, 0.6), (4.0, 0.4), (5.0, 0.25), (7.0, 0.1)], |t| {
                        swell(t, 0.6, 0.07, 0.2) * (1.0 + 0.2 * sine(6.0, t))
                    });
                lay(&mut out, &conch, at, 0.8);
            }
            for i in 0..8 {
                lay(&mut out, &puff(540 + i, 0.04, 2600.0, 1900.0, 7.0, 80.0), 0.14 * i as f32, 0.6);
            }
        }
        Side::Vit => {
            for i in 0..6 {
                let hz = if i % 2 == 0 { 1174.7 } else { 1661.2 };
                lay(&mut out, &glass(hz, 0.4), 0.13 * i as f32, 0.6);
                lay(&mut out, &bowl(hz * 0.5, 0.35, 0.02), 0.13 * i as f32, 0.5);
            }
        }
    }
    room(&out, RATE, 0.3, 0.4)
}
/// Bowls struck one after the other: when, how high, how long.
fn chimes(notes: &[(f32, f32, f32)]) -> Wave {
    let mut out = Wave::new();
    for (at, hz, long) in notes {
        lay(&mut out, &bowl(*hz, *long, 0.015), *at, 0.6);
        lay(&mut out, &glass(hz * 2.0, long * 0.6), *at, 0.12);
    }
    out
}
/// Somebody in a chapter begins to speak: two soft notes, coloured by the people. `None` is the moon itself.
pub fn speaks(side: Option<Side>, _: u32) -> Wave {
    let out = match side {
        // A small bell on deck.
        Some(Side::Rig) => all(&[(0.0, 0.8, chimes(&[(0.0, 440.0, 0.4), (0.15, 587.3, 0.6)])), (0.0, 0.14, iron(880.0, 0.3))]),
        Some(Side::Brine) => all(&[
            (0.0, 0.8, chimes(&[(0.0, 293.7, 0.5), (0.18, 311.1, 0.7)])),
            (0.0, 0.4, bubble(440.0, 0.16)),
            (0.18, 0.4, bubble(620.0, 0.2)),
        ]),
        Some(Side::Vit) => all(&[(0.0, 0.8, chimes(&[(0.0, 880.0, 0.4), (0.12, 830.6, 0.6)])), (0.12, 0.2, glass(1661.2, 0.5))]),
        None => all(&[(0.0, 0.8, bowl(220.0, 1.2, 0.12)), (0.25, 0.6, bowl(329.6, 1.1, 0.12))]),
    };
    room(&out, RATE, 0.35, 0.5)
}
/// A goal is reached: three notes up.
pub fn reached(_: u32) -> Wave {
    room(&chimes(&[(0.0, 587.3, 0.4), (0.11, 740.0, 0.4), (0.22, 880.0, 0.9)]), RATE, 0.35, 0.5)
}
/// New goals: a page turns, and two notes leave the end open.
pub fn next_step(_: u32) -> Wave {
    room(
        &all(&[(0.0, 0.25, whoosh(560, 0.3, 900.0, 3000.0)), (0.12, 0.9, chimes(&[(0.0, 440.0, 0.4), (0.18, 659.3, 0.9)]))]),
        RATE,
        0.35,
        0.5,
    )
}
/// The chapter is won. Softer than [`won`], which follows when the last words are said.
pub fn chapter_won(_: u32) -> Wave {
    let notes = [(0.0, 293.7, 1.6), (0.16, 440.0, 1.4), (0.32, 587.3, 1.3), (0.48, 740.0, 1.2), (0.64, 880.0, 1.2), (0.86, 1174.7, 1.4)];
    room(&chimes(&notes), RATE, 0.4, 0.7)
}
pub fn chapter_lost(_: u32) -> Wave {
    let notes = [(0.0, 587.3, 0.8), (0.3, 523.3, 0.8), (0.6, 440.0, 0.9), (0.95, 349.2, 1.2), (1.35, 293.7, 1.6)];
    room(&all(&[(0.0, 0.9, chimes(&notes)), (1.35, 0.5, bowl(146.8, 1.6, 0.08))]), RATE, 0.4, 0.7)
}
/// Somebody is out of the game.
pub fn gong(_: u32) -> Wave {
    let tones = [
        (98.0, 1.0, 1.1, 0.0),
        (147.3, 0.7, 1.3, 0.0),
        (211.0, 0.6, 1.5, 0.1),
        (293.0, 0.5, 1.9, 0.2),
        (418.0, 0.45, 2.3, 0.28),
        (587.0, 0.35, 2.8, 0.34),
    ];
    let out = make(2.6, |t| {
        tones
            .iter()
            .map(|(hz, s, speed, late)| sine(*hz, t) * (1.0 + 0.2 * sine(3.1, t)) * s * fade(t, *speed) * (t / (late + 0.01)).min(1.0))
            .sum()
    });
    room(&all(&[(0.0, 1.0, out), (0.0, 0.7, warm(thump(0.3, 160.0, 70.0, 12.0), 1.8))]), RATE, 0.35, 0.4)
}
/// All three peoples play together.
pub fn won(_: u32) -> Wave {
    all(&[
        (0.0, 0.7, play(Side::Rig, &[(0.0, 0.0, 0.3), (0.3, 4.0, 0.3), (0.6, 7.0, 0.3), (0.9, 12.0, 1.5), (0.9, 4.0, 1.5)])),
        (0.9, 0.5, play(Side::Vit, &[(0.0, 12.0, 0.4), (0.12, 16.0, 0.4), (0.24, 19.0, 0.4), (0.36, 24.0, 1.2)])),
        (0.0, 0.4, play(Side::Brine, &[(0.0, -12.0, 0.9), (0.9, -5.0, 0.5), (1.2, 0.0, 1.6)])),
        (0.9, 0.3, gong(0)),
    ])
}
pub fn lost(_: u32) -> Wave {
    all(&[
        (0.0, 0.7, play(Side::Brine, &[(0.0, 7.0, 0.7), (0.6, 5.0, 0.7), (1.2, 1.0, 0.7), (1.8, 0.0, 1.8), (1.8, -12.0, 1.8)])),
        (1.8, 0.5, gong(0)),
        (1.9, 0.35, shards(550, 1.2, 14, 700.0, 2600.0)),
    ])
}
