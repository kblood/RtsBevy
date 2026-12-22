//! Every weapon, how it leaves and how it lands. `take` gives another one of the same kind.

use crate::{dsp::*, voices::Side};

/// The contract's `ShotKind`, with whose blow it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gun {
    Blow(Side),
    Nail,
    Harpoon,
    Flame,
    Pile,
    Flak,
    Bomb,
    Bubble,
    Spines,
    Lightning,
    Pearl,
    Poison,
    Sting,
    Ray,
    Beam,
    Fire,
    Shard,
}
impl Gun {
    pub const ALL: [Gun; 19] = [
        Gun::Blow(Side::Rig),
        Gun::Blow(Side::Brine),
        Gun::Blow(Side::Vit),
        Gun::Nail,
        Gun::Bubble,
        Gun::Ray,
        Gun::Harpoon,
        Gun::Flame,
        Gun::Pile,
        Gun::Flak,
        Gun::Bomb,
        Gun::Spines,
        Gun::Lightning,
        Gun::Pearl,
        Gun::Poison,
        Gun::Sting,
        Gun::Beam,
        Gun::Fire,
        Gun::Shard,
    ];
    /// Those fired most have most takes.
    pub fn takes(self) -> u32 {
        match self {
            Gun::Nail | Gun::Bubble | Gun::Ray => 4,
            Gun::Blow(_) | Gun::Lightning | Gun::Shard => 3,
            _ => 2,
        }
    }
}

fn boom(seed: u32, long: f32, deep: f32) -> Wave {
    all(&[
        (0.0, 0.8, warm(thump(long, deep * 3.6, deep, 5.0 / long), 2.6)),
        (0.0, 1.0, puff(seed, long, 2100.0, 170.0, 0.7, 5.0 / long)),
        (0.06, 1.2, grit(seed + 5, long, 34.0, 300.0, 1700.0)),
    ])
}
fn wood(k: f32) -> Wave {
    body(0.12, &[(420.0 * k, 1.0, 42.0), (1010.0 * k, 0.5, 60.0), (1730.0 * k, 0.25, 80.0)])
}

pub fn shoot(gun: Gun, take: u32) -> Wave {
    let k = 1.0 + 0.07 * take as f32;
    let seed = 300 + take * 7;
    match gun {
        Gun::Blow(Side::Rig) => all(&[
            (0.0, 0.9, whoosh(seed, 0.26, 180.0, 900.0 * k)),
            (0.02, 0.5, steam(seed + 1, 0.16, 2600.0)),
            (0.0, 0.4, thump(0.14, 140.0, 70.0, 24.0)),
        ]),
        Gun::Blow(Side::Brine) => {
            // A claw opens and snaps.
            let mut out = all(&[
                (0.0, 0.7, whoosh(seed, 0.13, 500.0, 1900.0 * k)),
                (0.1, 0.9, wood(1.9 * k)),
                (0.1, 0.7, puff(seed, 0.03, 4200.0, 2600.0, 1.0, 100.0)),
            ]);
            lay(&mut out, &bubble(700.0 * k, 0.07), 0.13, 0.35);
            out
        }
        Gun::Blow(Side::Vit) => {
            let sing = glide(0.32, 2100.0 * k, 2900.0 * k, &[(1.0, 1.0), (1.503, 0.6), (2.76, 0.3)], |t| swell(t, 0.32, 0.07, 0.24));
            all(&[(0.0, 0.9, whoosh(seed, 0.2, 900.0, 4200.0)), (0.02, 0.28, sing)])
        }
        // Compressed air, a slap, the empty belt.
        Gun::Nail => all(&[
            (0.0, 0.8, puff(seed, 0.07, 3400.0 * k, 1200.0, 0.9, 55.0)),
            (0.0, 0.7, thump(0.09, 330.0 * k, 130.0, 40.0)),
            (0.012, 0.35, iron(1480.0 * k, 0.1)),
            (0.03, 0.22, steam(seed, 0.12, 5200.0)),
        ]),
        Gun::Harpoon => room(
            &all(&[
                (0.0, 0.9, puff(seed, 0.14, 2600.0, 500.0, 0.7, 26.0)),
                (0.0, 0.8, warm(thump(0.2, 290.0 * k, 75.0, 18.0), 1.8)),
                // The line that runs out.
                (0.05, 0.3, glide(0.4, 1900.0 * k, 900.0, &[(1.0, 1.0), (2.4, 0.4)], |t| fade(t, 9.0) * (0.6 + 0.4 * sine(61.0, t)))),
                (0.0, 0.35, iron(880.0 * k, 0.4)),
            ]),
            RATE,
            0.3,
            0.4,
        ),
        Gun::Flame | Gun::Fire => {
            let (mut dice, mut f, mut g) = (Chance::new(seed), Filter::new(RATE), Filter::new(RATE));
            let (low, long) = if gun == Gun::Flame { (260.0, 0.62) } else { (420.0, 0.5) };
            let roar = make(long, |t| {
                let n = dice.noise();
                let crack = if dice.unit() > 0.9985 { 3.0 } else { 0.0 };
                (f.step(n, low + 900.0 * k * fade(t, 5.0), 0.8).band * 1.6 + g.step(crack, 2400.0, 2.0).band * 2.0)
                    * swell(t, long, 0.04, 0.4)
            });
            let mut out = all(&[(0.0, 1.0, roar)]);
            if gun == Gun::Flame {
                lay(&mut out, &steam(seed + 2, 0.5, 3600.0), 0.0, 0.25);
            } else {
                lay(&mut out, &shards(seed, 0.3, 7, 1800.0, 4200.0), 0.0, 0.3);
            }
            out
        }
        // The driving tower lets its weight fall.
        Gun::Pile => room(
            &all(&[
                (0.0, 0.5, steam(seed, 0.3, 2200.0)),
                (0.03, 1.0, boom(seed + 1, 0.55, 46.0)),
                (0.03, 0.55, iron(196.0 * k, 1.1)),
                (0.05, 0.4, whoosh(seed + 2, 0.7, 260.0, 900.0)),
            ]),
            RATE,
            0.35,
            0.5,
        ),
        Gun::Flak => {
            let mut out = Wave::new();
            for i in 0..3 {
                let at = i as f32 * 0.055;
                lay(&mut out, &puff(seed + i, 0.08, 1900.0 * k, 600.0, 0.9, 45.0), at, 0.9);
                lay(&mut out, &thump(0.1, 240.0 + 30.0 * i as f32, 95.0, 34.0), at, 0.9);
            }
            lay(&mut out, &iron(620.0 * k, 0.25), 0.0, 0.25);
            out
        }
        Gun::Bomb => {
            let fall = glide(0.6, 1300.0 * k, 520.0, &[(1.0, 1.0), (2.0, 0.15)], |t| swell(t, 0.6, 0.2, 0.25));
            all(&[(0.0, 0.8, iron(260.0 * k, 0.4)), (0.0, 0.5, thump(0.15, 160.0, 80.0, 22.0)), (0.1, 0.22, fall)])
        }
        // A snap, then the bubble it throws.
        Gun::Bubble => all(&[
            (0.0, 0.7, puff(seed, 0.04, 5200.0 * k, 2600.0, 0.9, 90.0)),
            (0.0, 0.5, wood(1.6 * k)),
            (0.01, 0.9, bubble(330.0 * k, 0.17)),
            (0.06, 0.4, bubble(620.0 * k, 0.09)),
        ]),
        Gun::Spines => {
            let mut dice = Chance::new(seed);
            let mut out = all(&[(0.0, 0.8, whoosh(seed, 0.2, 700.0, 3000.0))]);
            for _ in 0..8 {
                lay(&mut out, &wood(dice.between(2.2, 4.2)), dice.between(0.0, 0.14), dice.between(0.2, 0.6));
            }
            out
        }
        Gun::Lightning => {
            // Breaks and starts anew many times a second.
            let mut dice = Chance::new(seed);
            let (mut turn, mut on, mut f) = (0.0f32, 1.0f32, Filter::new(RATE));
            let arc = make(0.38, |t| {
                if dice.unit() > 0.996 {
                    on = dice.between(0.15, 1.0);
                }
                turn = (turn + (110.0 * k + 60.0 * dice.noise()) / RATE as f32).fract();
                let buzz = (turn * 2.0 - 1.0) + 0.7 * dice.noise();
                f.step(buzz, 1500.0 + 2600.0 * on, 1.1).band * on * fade(t, 6.5)
            });
            all(&[(0.0, 1.0, arc), (0.0, 0.7, puff(seed, 0.03, 6000.0, 3000.0, 0.8, 90.0)), (0.0, 0.3, thump(0.2, 200.0, 60.0, 16.0))])
        }
        Gun::Pearl => room(
            &all(&[
                (0.0, 0.9, glide(0.3, 95.0 * k, 260.0 * k, &[(1.0, 1.0), (2.0, 0.5), (3.0, 0.3)], |t| swell(t, 0.3, 0.05, 0.14))),
                (0.2, 0.9, bubble(210.0 * k, 0.2)),
                (0.2, 0.6, puff(seed, 0.12, 900.0, 400.0, 1.2, 24.0)),
                (0.24, 0.12, glass(1318.0 * k, 0.5)),
            ]),
            RATE,
            0.35,
            0.35,
        ),
        Gun::Poison => all(&[
            (0.0, 0.8, steam(seed, 0.5, 1500.0)),
            (0.0, 0.6, bubbles(seed, 0.35, 12, 180.0, 640.0)),
            (0.0, 0.5, glide(0.3, 220.0 * k, 120.0, &[(1.0, 1.0), (2.0, 0.5)], |t| swell(t, 0.3, 0.02, 0.2))),
        ]),
        Gun::Sting => all(&[
            (0.0, 0.8, whoosh(seed, 0.14, 900.0, 3600.0 * k)),
            (0.07, 0.8, glide(0.16, 900.0 * k, 260.0, &[(1.0, 1.0), (2.0, 0.4)], |t| fade(t, 20.0))),
            (0.08, 0.5, puff(seed + 1, 0.04, 3600.0, 2000.0, 1.4, 80.0)),
        ]),
        // A plucked ray: a glass note that starts high and settles.
        Gun::Ray => {
            let hz = 880.0 * [1.0, 1.122, 1.335, 0.891][take as usize % 4];
            let mut turn = 0.0f32;
            let ray = make(0.3, |t| {
                turn += hz * (1.0 + 2.2 * fade(t, 40.0)) / RATE as f32;
                (sine(1.0, turn) + 0.4 * sine(2.005, turn) + 0.2 * sine(3.01, turn)) * fade(t, 13.0) * (t * 700.0).min(1.0)
            });
            all(&[(0.0, 0.8, ray), (0.0, 0.3, puff(seed, 0.05, 7500.0, 5000.0, 1.5, 60.0)), (0.0, 0.2, glass(hz * 2.0, 0.3))])
        }
        Gun::Beam => {
            let hz = 220.0 * k;
            let over = [(1.0, 0.8), (2.003, 0.6), (3.0, 0.45), (4.51, 0.3), (6.02, 0.2)];
            let hum = glide(0.85, hz, hz * 1.5, &over, |t| swell(t, 0.85, 0.12, 0.4) * (1.0 + 0.2 * sine(31.0, t)));
            room(
                &all(&[(0.0, 0.8, hum), (0.0, 0.5, whoosh(seed, 0.8, 2200.0, 6500.0)), (0.1, 0.25, bowl(hz * 4.0, 0.8, 0.1))]),
                RATE,
                0.3,
                0.3,
            )
        }
        Gun::Shard => all(&[
            (0.0, 0.8, whoosh(seed, 0.16, 1800.0, 6200.0)),
            (0.0, 0.7, shards(seed, 0.13, 6, 2100.0 * k, 5200.0)),
            (0.0, 0.2, bowl(740.0 * k, 0.3, 0.02)),
        ]),
    }
}

pub fn hit(gun: Gun, take: u32) -> Wave {
    let k = 1.0 + 0.08 * take as f32;
    let seed = 460 + take * 7;
    match gun {
        Gun::Blow(Side::Rig) => all(&[
            (0.0, 0.9, warm(thump(0.2, 230.0 * k, 72.0, 20.0), 1.8)),
            (0.0, 0.5, iron(420.0 * k, 0.3)),
            (0.0, 0.6, puff(seed, 0.07, 1600.0, 600.0, 0.9, 45.0)),
        ]),
        Gun::Blow(Side::Brine) => all(&[
            (0.0, 0.8, thump(0.12, 260.0 * k, 110.0, 30.0)),
            (0.0, 0.8, wood(1.3 * k)),
            (0.02, 0.6, grit(seed, 0.12, 60.0, 900.0, 2600.0)),
        ]),
        Gun::Blow(Side::Vit) => all(&[
            (0.0, 0.6, puff(seed, 0.05, 5200.0, 3000.0, 1.0, 70.0)),
            (0.0, 0.5, glass(1760.0 * k, 0.25)),
            (0.0, 0.6, thump(0.09, 240.0, 120.0, 40.0)),
        ]),
        Gun::Nail => {
            all(&[(0.0, 0.9, wood(1.4 * k)), (0.0, 0.4, puff(seed, 0.03, 4000.0, 2500.0, 1.0, 110.0)), (0.0, 0.4, iron(1900.0 * k, 0.1))])
        }
        Gun::Harpoon => all(&[
            (0.0, 0.9, thump(0.2, 280.0 * k, 80.0, 20.0)),
            (0.0, 0.6, wood(0.9 * k)),
            (0.01, 0.3, glide(0.4, 160.0, 150.0, &[(1.0, 1.0), (3.1, 0.6), (5.2, 0.4)], |t| fade(t, 9.0) * sine(27.0, t))),
        ]),
        Gun::Flame | Gun::Fire => all(&[(0.0, 0.9, steam(seed, 0.3, 1300.0 * k)), (0.0, 0.8, grit(seed, 0.3, 46.0, 900.0, 3400.0))]),
        Gun::Pile => room(
            &all(&[(0.0, 1.0, boom(seed, 0.8, 40.0)), (0.0, 0.5, iron(150.0 * k, 0.9)), (0.0, 0.5, thump(0.5, 90.0, 34.0, 7.0))]),
            RATE,
            0.35,
            0.5,
        ),
        Gun::Flak => all(&[(0.0, 0.9, boom(seed, 0.28, 90.0)), (0.0, 0.4, puff(seed + 3, 0.1, 5200.0, 1800.0, 0.8, 34.0))]),
        Gun::Bomb => room(
            &all(&[
                (0.0, 1.0, boom(seed, 0.95, 38.0)),
                (0.05, 0.35, iron(330.0 * k, 0.6)),
                (0.22, 0.3, iron(510.0 * k, 0.4)),
                (0.38, 0.2, iron(410.0, 0.4)),
            ]),
            RATE,
            0.35,
            0.5,
        ),
        // It collapses: a dull knock, then small ones rise.
        Gun::Bubble => all(&[
            (0.0, 0.9, thump(0.1, 420.0 * k, 130.0, 32.0)),
            (0.0, 0.5, puff(seed, 0.05, 1800.0, 700.0, 1.0, 60.0)),
            (0.03, 0.6, bubbles(seed, 0.16, 5, 420.0, 1300.0)),
        ]),
        Gun::Spines => all(&[
            (0.0, 0.8, boom(seed, 0.3, 80.0)),
            (0.0, 0.9, bubbles(seed, 0.22, 10, 240.0, 900.0)),
            (0.02, 0.6, grit(seed + 1, 0.3, 50.0, 1500.0, 4200.0)),
        ]),
        Gun::Lightning => all(&[
            (0.0, 0.9, puff(seed, 0.05, 4600.0 * k, 1800.0, 0.8, 60.0)),
            (0.03, 0.6, puff(seed + 1, 0.03, 5600.0, 3000.0, 1.0, 90.0)),
            (0.0, 0.5, glide(0.14, 1300.0, 240.0, &[(1.0, 1.0), (3.0, 0.4)], |t| fade(t, 24.0))),
        ]),
        Gun::Pearl => room(
            &all(&[
                (0.0, 0.9, boom(seed, 0.5, 58.0)),
                (0.0, 0.9, bubbles(seed, 0.45, 16, 160.0, 800.0)),
                (0.0, 0.3, glass(1050.0 * k, 0.3)),
            ]),
            RATE,
            0.3,
            0.35,
        ),
        Gun::Poison => all(&[(0.0, 0.8, steam(seed, 0.36, 2300.0 * k)), (0.0, 0.5, bubbles(seed, 0.3, 9, 300.0, 1100.0))]),
        Gun::Sting => all(&[
            (0.0, 0.7, puff(seed, 0.05, 2600.0, 1100.0, 1.2, 60.0)),
            (0.0, 0.7, thump(0.09, 300.0 * k, 130.0, 38.0)),
            (0.02, 0.4, steam(seed + 1, 0.2, 4200.0)),
        ]),
        Gun::Ray => {
            all(&[(0.0, 0.7, glass(1480.0 * k, 0.16)), (0.0, 0.7, steam(seed, 0.16, 4600.0)), (0.0, 0.4, thump(0.07, 260.0, 130.0, 44.0))])
        }
        Gun::Beam => all(&[
            (0.0, 0.8, steam(seed, 0.45, 2700.0)),
            (0.0, 0.7, grit(seed, 0.4, 44.0, 1300.0, 5000.0)),
            (0.0, 0.4, thump(0.24, 170.0 * k, 60.0, 14.0)),
        ]),
        Gun::Shard => {
            all(&[(0.0, 0.8, shards(seed, 0.12, 7, 1900.0 * k, 5600.0)), (0.0, 0.6, puff(seed, 0.04, 4800.0, 2800.0, 1.0, 80.0))])
        }
    }
}

/// What is struck answers: plates, shell, panes.
pub fn skin(side: Side, take: u32) -> Wave {
    let k = [1.0, 1.17, 0.88][take as usize % 3];
    match side {
        Side::Rig => all(&[(0.0, 0.8, iron(540.0 * k, 0.24)), (0.0, 0.5, thump(0.1, 210.0 * k, 110.0, 34.0))]),
        Side::Brine => all(&[
            (0.0, 0.8, body(0.12, &[(310.0 * k, 1.0, 36.0), (690.0 * k, 0.5, 48.0)])),
            (0.0, 0.5, puff(560 + take, 0.09, 900.0, 380.0, 1.6, 34.0)),
        ]),
        Side::Vit => all(&[(0.0, 0.8, glass(1320.0 * k, 0.24)), (0.0, 0.3, puff(570 + take, 0.03, 6200.0, 4000.0, 1.2, 100.0))]),
    }
}
/// Light that takes a blow.
pub fn shield(take: u32) -> Wave {
    let hz = [659.3, 740.0, 587.3][take as usize % 3];
    all(&[
        (0.0, 0.8, bowl(hz, 0.4, 0.015)),
        (0.0, 0.4, bowl(hz * 2.52, 0.3, 0.01)),
        (0.0, 0.3, puff(580 + take, 0.06, 5200.0, 7000.0, 2.0, 40.0)),
    ])
}
/// Somebody falls. The largest take the ground with them.
pub fn fall(side: Side, size: u8, take: u32) -> Wave {
    let (n, k) = (f32::from(size.min(2)), 1.0 + 0.1 * take as f32);
    let seed = 600 + take * 11 + u32::from(size) * 37;
    let long = [0.4, 0.7, 1.3][usize::from(size.min(2))];
    let deep = [84.0, 58.0, 38.0][usize::from(size.min(2))];
    let mut out = match side {
        Side::Rig => {
            let mut out =
                all(&[(0.0, 0.9, boom(seed, long, deep)), (0.0, 0.5, iron(deep * 5.0 * k, long)), (0.1, 0.4, steam(seed, long, 2300.0))]);
            // Hub caps and tins.
            let mut dice = Chance::new(seed);
            for i in 0..4 + 3 * u32::from(size) {
                let at = long * (0.25 + 0.2 * i as f32 * dice.between(0.6, 1.0));
                lay(&mut out, &iron(dice.between(500.0, 1900.0) / (1.0 + 0.3 * n), dice.between(0.1, 0.35)), at, dice.between(0.1, 0.35));
            }
            out
        }
        Side::Brine => {
            let cry = glide(
                long,
                430.0 * k / (1.0 + 1.6 * n),
                130.0 / (1.0 + 1.2 * n),
                &[(1.0, 1.0), (2.0, 0.6), (3.0, 0.35), (5.0, 0.15)],
                |t| swell(t, long, 0.03, long * 0.7) * (1.0 + 0.3 * sine(19.0 - 4.0 * n, t)),
            );
            all(&[
                (0.0, 0.7, cry),
                (long * 0.3, 0.9, thump(0.3, deep * 3.0, deep, 12.0)),
                (long * 0.3, 0.7, puff(seed, 0.2, 800.0, 260.0, 1.6, 18.0)),
                (long * 0.35, 0.9, bubbles(seed, long, 10 + 8 * u32::from(size), 160.0, 900.0)),
            ])
        }
        Side::Vit => all(&[
            (0.0, 0.7, puff(seed, 0.12, 6400.0, 2600.0, 0.8, 30.0)),
            (0.0, 0.9, shards(seed, long, 14 + 12 * u32::from(size), 900.0 / (1.0 + 0.4 * n), 5200.0)),
            (
                0.0,
                0.5,
                glide(long, 660.0 * k / (1.0 + n), 330.0 / (1.0 + n), &[(1.0, 1.0), (1.5, 0.5), (2.76, 0.2)], |t| fade(t, 4.0 / long)),
            ),
            (0.0, 0.2 + 0.4 * n, thump(0.4, deep * 3.0, deep, 11.0)),
        ]),
    };
    if size == 2 {
        out = room(&out, RATE, 0.35, 0.7);
    }
    out
}
/// A building falls.
pub fn collapse(side: Side, take: u32) -> Wave {
    let seed = 660 + take * 13;
    let base = all(&[
        (0.0, 1.0, boom(seed, 1.3, 36.0)),
        (0.35, 0.7, boom(seed + 1, 0.9, 48.0)),
        (0.1, 1.0, grit(seed + 2, 1.6, 40.0, 240.0, 1500.0)),
    ]);
    room(&all(&[(0.0, 0.8, base), (0.05, 0.7, fall(side, 1, take + 2)), (0.4, 0.8, fall(side, 1, take + 4))]), RATE, 0.4, 0.7)
}
