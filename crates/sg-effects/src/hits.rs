//! How shots leave and how they end; blows at arm's length; what flies off whoever is hit.

use crate::{basics::*, looks::*, pool::*, stage::turn_of};
use bevy::math::Vec3;
use sg_contract::{People, ShotKind};
use sg_shape::{Ink, shade};

const STEAM: Ink = [0.85, 0.85, 0.88, 0.34];
pub const BOLT: Ink = [0.45, 0.85, 1.0, 1.0];
const NAIL: Ink = [1.0, 0.64, 0.2, 1.0];
pub const ACID: Ink = [0.34, 1.0, 0.045, 1.0];

/// The flash at the barrel. `scale`: 1 for one who stands as high as a person.
pub fn leaves(p: &mut Pool, shot: ShotKind, at: Vec3, to: Vec3, ink: Ink, scale: f32) {
    let way = (to - at).normalize_or(Vec3::Z);
    match shot {
        ShotKind::Nail => {
            flash(p, at, NAIL, 0.26 * scale);
            p.burst(2.0, |r| spray(r, at, way, 0.25, 7.0, hot(NAIL, 2.6), 0.03));
            // The empty strip falls out on one side.
            crumbs(p, at - way * 0.3, 0.6, GILT, 1.2, 0.035);
            p.lamp(at, NAIL, 0.5 * scale, 3.5, 0.07);
        }
        ShotKind::Harpoon => {
            flash(p, at, hex(0xFFE9C0), 0.42);
            p.burst(6.0, |r| cloud(r, at, way * 2.2, 0.16, STEAM, 0.7));
            p.mark(Mark { sign: Sign::Ring(0.3), at: at - Vec3::Y * 0.3, size: 0.8, ink: thin(FOAM, 0.35), life: 0.25, ..Mark::default() });
        }
        ShotKind::Pile | ShotKind::Flak | ShotKind::Bomb => {
            let how = if shot == ShotKind::Pile { 1.0 } else { 0.45 } * scale;
            if shot != ShotKind::Bomb {
                flash(p, at, FIRE, 0.75 * how + 0.2);
                p.burst(9.0 * how, |r| spray(r, at, way, 0.35, 9.0, hot(GOLD, 2.4), 0.05));
                p.lamp(at, FIRE, 2.2 * how, 7.0, 0.16);
            }
            p.burst(9.0 * how, |r| cloud(r, at, way * 3.0, 0.3 * how, SMOKE, 1.1));
            if shot == ShotKind::Pile {
                // The ground jumps under the legs.
                let foot = Vec3::new(at.x, p.floor, at.z) - Vec3::new(way.x, 0.0, way.z) * 1.6;
                dust(p, foot, 2.2, 14.0, DUST);
                p.shake(at, 0.07 * how);
            }
        }
        ShotKind::Bubble => {
            // Two claws snap: a ring of pressure, a few drops.
            p.mark(Mark { sign: Sign::Bubble, at, size: 0.42 * scale, ink: thin(BOLT, 0.7), life: 0.16, ..Mark::default() });
            flash(p, at, BOLT, 0.22 * scale);
            p.burst(5.0, |r| drop(r, at, way, 3.0, [0.7, 1.0, 1.0, 0.8], 0.05));
        }
        ShotKind::Lightning => {
            flash(p, at, BOLT, 0.55 * scale);
            sparks(p, at, way, BOLT, 7.0, 3.0);
            p.lamp(at, BOLT, 1.4, 6.0, 0.18);
        }
        ShotKind::Pearl => {
            p.burst(10.0, |r| drop(r, at, way + Vec3::Y * 0.5, 4.0, [0.8, 0.95, 1.0, 0.8], 0.08));
            flash(p, at, SALT, 0.5);
            bubbles(p, at, 0.3, 4.0, BOLT);
        }
        ShotKind::Poison | ShotKind::Sting | ShotKind::Spines => {
            let c = if shot == ShotKind::Poison { ACID } else { ink };
            p.burst(5.0, |r| drop(r, at, way, 3.0, thin(shade(c, 0.8), 0.9), 0.06));
            flash(p, at, c, 0.25);
        }
        ShotKind::Ray | ShotKind::Beam => {
            flash(p, at, ink, if shot == ShotKind::Beam { 0.8 } else { 0.4 } * scale);
            glitter(p, at, 0.15, 3.0, ink);
            p.lamp(at, ink, 0.9 * scale, 5.0, 0.2);
        }
        ShotKind::Shard => {
            flash(p, at, ink, 0.35);
            panes(p, at, 1.0, &SIX, 1.0, 0.08);
        }
        ShotKind::Fire | ShotKind::Flame => {
            flash(p, at, FIRE, 0.4 * scale);
            p.lamp(at, FIRE, 1.2 * scale, 5.0, 0.35);
        }
        ShotKind::Blow => {}
    }
}
fn spray(r: &mut Rand, at: Vec3, way: Vec3, spread: f32, speed: f32, ink: Ink, size: f32) -> Bit {
    let go = (way + r.dir() * spread) * speed * r.within(0.4, 1.0);
    Bit { form: Form::Streak, at, go, drag: 5.0, life: r.within(0.08, 0.22), size, grow: 0.01, ink, end: shade(ink, 0.5), ..Bit::default() }
}
fn cloud(r: &mut Rand, at: Vec3, go: Vec3, size: f32, ink: Ink, life: f32) -> Bit {
    Bit {
        at: at + r.dir() * size * 0.6,
        go: go * r.within(0.3, 1.0) + r.dir() * 0.5,
        drag: 3.0,
        pull: -0.4,
        life: life * r.within(0.5, 1.1),
        size: size * r.within(0.6, 1.0),
        grow: size * 2.6,
        ink,
        end: clear(ink),
        add: false,
        spin: r.both(),
        ..Bit::default()
    }
}
fn drop(r: &mut Rand, at: Vec3, way: Vec3, speed: f32, ink: Ink, size: f32) -> Bit {
    Bit {
        form: Form::Drop,
        at: at + r.dir() * 0.1,
        go: (way + r.dir() * 0.7 + Vec3::Y * 0.4) * speed * r.within(0.4, 1.1),
        pull: 9.0,
        life: r.within(0.25, 0.6),
        size: size * r.within(0.6, 1.2),
        grow: size * 0.4,
        ink,
        end: thin(ink, ink[3] * 0.5),
        add: false,
        ..Bit::default()
    }
}
pub fn lamp_of(p: &mut Pool, shot: ShotKind, at: Vec3) {
    if shot == ShotKind::Pearl {
        p.lamp(at, SALT, 0.8, 5.0, 0.0);
    }
}

/// Those that are there at once: rays, beams and lightning, from barrel to goal.
pub fn line(p: &mut Pool, shot: ShotKind, from: Vec3, to: Vec3, ink: Ink, scale: f32) {
    match shot {
        ShotKind::Lightning => {
            for (size, life) in [(0.095, 0.26), (0.05, 0.17)] {
                p.mark(Mark { sign: Sign::Bolt { to }, at: from, size: size * scale, ink: hot(BOLT, 2.2), life, ..Mark::default() });
            }
            p.lamp(from.lerp(to, 0.6), BOLT, 1.2, 6.0, 0.2);
        }
        ShotKind::Beam => {
            p.mark(Mark { sign: Sign::Ray { to }, at: from, size: 0.17 * scale, ink: hot(ink, 2.4), life: 0.42, ..Mark::default() });
            // Motes stay hanging in the air where the light has been.
            let far = from.distance(to);
            p.burst(far * 1.4, |r| {
                let at = from.lerp(to, r.one()) + r.dir() * 0.18;
                Bit {
                    form: if r.one() < 0.5 { Form::Star } else { Form::Soft },
                    at,
                    go: r.dir() * 0.4 + Vec3::Y * 0.3,
                    life: r.within(0.25, 0.75),
                    size: r.within(0.05, 0.12),
                    grow: 0.02,
                    ink: hot(ink, 2.0),
                    end: ink,
                    spin: r.both() * 4.0,
                    ..Bit::default()
                }
            });
            p.lamp(from.lerp(to, 0.5), ink, 1.6, 8.0, 0.3);
        }
        ShotKind::Ray => {
            p.mark(Mark { sign: Sign::Ray { to }, at: from, size: 0.065 * scale, ink: hot(ink, 2.2), life: 0.24, ..Mark::default() });
        }
        _ => {}
    }
}

/// Where a shot lands. `splash` in metres, 0 when it only strikes one; `wet`: on open water.
pub fn lands(p: &mut Pool, shot: ShotKind, at: Vec3, way: Vec3, splash: f32, ink: Ink, wet: bool, high: bool) {
    let foot = Vec3::new(at.x, p.floor, at.z);
    if wet && !high && shot != ShotKind::Blow {
        crate::basics::splash(p, foot, 0.5 + splash * 0.4, 8.0 + splash * 8.0);
    }
    match shot {
        ShotKind::Nail => {
            impact(p, at, -way, NAIL, 0.45);
        }
        ShotKind::Harpoon => {
            impact(p, at, way, [0.9, 0.95, 1.0, 1.0], 1.2);
            crumbs(p, at, 3.0, RUST, 3.0, 0.07);
        }
        ShotKind::Pile => {
            let r = splash.max(1.2);
            flash(p, at, FIRE, r * 0.55);
            sparks(p, at, Vec3::Y, GOLD, 14.0, 7.0);
            crumbs(p, foot + Vec3::Y * 0.2, 16.0, SAND, 5.5, 0.16);
            crumbs(p, foot + Vec3::Y * 0.2, 4.0, IRON, 5.0, 0.12);
            ring_of_dust(p, foot, r * 1.35, if wet { FOAM } else { DUST });
            smoke(p, at, r * 0.3, 5.0, 0.5);
            p.mark(Mark { sign: Sign::Cracks, at: foot, size: r * 0.95, ink: thin(EMBER, 0.6), life: 1.6, ..Mark::default() });
            p.lamp(at + Vec3::Y * 0.6, FIRE, 2.6, r * 3.0 + 3.0, 0.3);
            p.shake(at, 0.16);
        }
        ShotKind::Flak => {
            // Black puffs with a hot heart.
            flash(p, at, FIRE, 0.6);
            p.burst(7.0, |r| {
                let way = r_dir(r) * 1.2;
                cloud(r, at, way, 0.34, [0.07, 0.06, 0.065, 0.75], 1.2)
            });
            sparks(p, at, Vec3::ZERO, GOLD, 8.0, 5.0);
            p.lamp(at, FIRE, 1.0, 6.0, 0.14);
        }
        ShotKind::Bomb => {
            blast(p, foot, splash.max(1.5), 1.15);
            crumbs(p, foot + Vec3::Y * 0.3, 7.0, RUST, 5.0, 0.13);
            p.burst(1.2, |r| wheel(r, foot, 0.2, 3.0));
        }
        ShotKind::Bubble => {
            p.mark(Mark { sign: Sign::Bubble, at, size: 0.55, ink: thin(BOLT, 0.9), life: 0.15, ..Mark::default() });
            p.burst(9.0, |r| drop(r, at, Vec3::Y * 0.3, 3.4, [0.7, 1.0, 1.0, 0.85], 0.055));
            bubbles(p, at, 0.2, 2.0, BOLT);
        }
        ShotKind::Spines => {
            let r = splash.max(1.0);
            flash(p, at, SALT, r * 0.5);
            p.burst(34.0, |r2| {
                let out = (r2.flat() + Vec3::Y * r2.within(0.0, 0.7)).normalize_or(Vec3::Y);
                Bit {
                    form: Form::Splinter,
                    at: at + out * 0.3,
                    go: out * r * r2.within(3.0, 6.5),
                    pull: 5.0,
                    drag: 2.0,
                    life: r2.within(0.35, 0.8),
                    size: 0.075,
                    grow: 0.05,
                    ink: if r2.one() < 0.5 { [0.1, 0.04, 0.24, 1.0] } else { [1.0, 0.4, 0.3, 1.0] },
                    end: [0.8, 0.6, 0.4, 1.0],
                    add: false,
                    turn: r2.one() * 6.0,
                    spin: r2.both() * 3.0,
                    lands: true,
                    ..Bit::default()
                }
            });
            p.burst(12.0, |r| drop(r, at, Vec3::Y, 4.0, [0.07, 0.03, 0.2, 0.9], 0.1));
            shock(p, foot, r, SALT);
            p.shake(at, 0.05);
        }
        ShotKind::Lightning => {
            flash(p, at, BOLT, 0.5);
            sparks(p, at, Vec3::Y, BOLT, 9.0, 4.0);
            p.mark(Mark { sign: Sign::Cracks, at: foot, size: 0.6, ink: hot(BOLT, 1.6), life: 0.35, ..Mark::default() });
        }
        ShotKind::Pearl => {
            let r = splash.max(1.2);
            flash(p, at, [1.0, 0.85, 0.9, 1.0], r * 0.8);
            p.burst(20.0, |r2| drop(r2, foot + Vec3::Y * 0.3, Vec3::Y * 1.4, 4.6, [0.75, 0.95, 1.0, 0.9], 0.1));
            foam(p, foot, r, 12.0);
            shock(p, foot, r * 1.15, BOLT);
            glitter(p, at, r * 0.5, 10.0, [1.0, 0.8, 0.88, 1.0]);
            p.lamp(at + Vec3::Y * 0.5, SALT, 1.8, r * 3.0 + 2.0, 0.35);
            p.shake(at, 0.08);
        }
        ShotKind::Poison | ShotKind::Sting => {
            let c = if shot == ShotKind::Poison { ACID } else { [0.55, 0.12, 0.8, 1.0] };
            p.burst(8.0, |r| drop(r, at, -way * 0.4 + Vec3::Y * 0.5, 3.0, thin(shade(c, 0.8), 0.95), 0.07));
            mist(p, at - Vec3::Y * 0.4, 0.3, 3.0, thin(shade(c, 0.4), 0.4), 0.35);
            flash(p, at, c, 0.25);
        }
        ShotKind::Ray => {
            flash(p, at, ink, 0.4);
            sparks(p, at, -way, ink, 6.0, 3.0);
        }
        ShotKind::Beam => {
            impact(p, at, way, ink, 1.4);
            smoke(p, at, 0.1, 2.0, 0.25);
        }
        ShotKind::Fire => {
            let r = splash.max(0.8);
            flames(p, at, Vec3::Y * 1.4, r * 0.4, 12.0, 0.42);
            sparks(p, at, Vec3::Y, GOLD, 7.0, 4.0);
            p.lamp(at + Vec3::Y * 0.4, FIRE, 1.4, 5.0, 0.35);
        }
        ShotKind::Flame => {
            flames(p, at, Vec3::Y * 0.8, 0.25, 4.0, 0.26);
            sparks(p, at, Vec3::Y, GOLD, 4.0, 3.0);
        }
        ShotKind::Shard => {
            let c = p.rand.pick(&SIX);
            flash(p, at, c, 0.6);
            panes(p, at, 10.0, &SIX, 4.0, 0.12);
        }
        ShotKind::Blow => impact(p, at, way, hex(0xFFE9C0), 0.7),
    }
}
fn r_dir(r: &mut Rand) -> Vec3 {
    r.dir()
}
/// A wall of dust that runs outwards in a ring.
pub fn ring_of_dust(p: &mut Pool, at: Vec3, radius: f32, c: Ink) {
    p.burst(radius * 11.0, |r| {
        let out = r.flat();
        Bit {
            at: at + out * radius * 0.25 + Vec3::Y * 0.15,
            go: out * radius * r.within(2.4, 3.6) + Vec3::Y * r.within(0.2, 1.0),
            drag: 3.6,
            life: r.within(0.5, 1.0),
            size: 0.14 * radius.sqrt(),
            grow: 0.55 * radius.sqrt(),
            ink: thin(shade(c, r.within(0.75, 1.2)), 0.42),
            end: clear(c),
            add: false,
            spin: r.both(),
            ..Bit::default()
        }
    });
    p.mark(Mark { sign: Sign::Ring(0.4), at, size: radius * 1.1, ink: thin(c, 0.6), life: 0.5, add: false, ..Mark::default() });
}
/// A wheel that has come off and rolls away.
pub fn wheel(r: &mut Rand, at: Vec3, size: f32, speed: f32) -> Bit {
    let go = r.flat() * speed * r.within(0.6, 1.2) + Vec3::Y * speed * r.within(0.5, 1.0);
    let life = r.within(1.6, 2.6);
    // It turns as fast as it runs.
    let spin = -speed / size.max(0.05) * 0.6;
    Bit {
        form: Form::Wheel,
        at: at + Vec3::Y * size,
        go,
        pull: 9.0,
        life,
        size,
        grow: size,
        ink: [0.05, 0.05, 0.06, 1.0],
        end: [0.05, 0.05, 0.06, 1.0],
        add: false,
        spin,
        lands: true,
        ..Bit::default()
    }
}

/// What a body itself gives off when it is hit: iron sparks, drops, chips of glass, crumbs of a wall.
pub fn chips(p: &mut Pool, l: &Look, at: Vec3, way: Vec3, hard: f32) {
    let n = hard.clamp(0.4, 3.0);
    match l.people {
        People::Rig if l.machine || l.building => {
            sparks(p, at, way * 0.4 + Vec3::Y * 0.4, GOLD, 4.0 * n, 3.6);
            crumbs(p, at, 0.8 * n, RUST, 2.4, 0.06);
        }
        // Folk in thick coats: only dust flies.
        People::Rig => dust(p, at - Vec3::Y * 0.2, 0.3, 2.0 * n, [0.6, 0.45, 0.3, 0.4]),
        People::Brine => p.burst(3.0 * n, |r| drop(r, at, way * 0.4 + Vec3::Y * 0.6, 2.6, [0.5, 0.95, 0.9, 0.85], 0.06)),
        People::Vit => panes(p, at, 1.2 * n, l.inks, 2.4, 0.07),
    }
}
/// Light took the blow: a pane of the shield shows for a moment.
pub fn shield(p: &mut Pool, l: &Look, at: Vec3) {
    let size = (l.tall * 0.62).max(l.wide * 1.15);
    p.mark(Mark { sign: Sign::Bubble, at, size, ink: thin(hot([0.6, 0.85, 1.0, 1.0], 1.2), 0.6), life: 0.26, ..Mark::default() });
    glitter(p, at, size * 0.6, 3.0, [0.7, 0.9, 1.0, 1.0]);
}

/// A blow at arm's length. `at`: where the weapon is; `feet`, `to`: who strikes and whom.
pub fn strikes(p: &mut Pool, l: &Look, feet: Vec3, at: Vec3, to: Vec3, second: bool) {
    let turn = turn_of(to - feet);
    let way = ahead(turn);
    let ink = l.ink();
    let reach = l.wide + 0.7 + l.tall * 0.25;
    let mid = feet + Vec3::Y * (at.y - feet.y).clamp(0.3, l.tall);
    let big = l.tall * 0.5;
    match l.strike {
        Strike::Slash | Strike::Twin => {
            let side = if second { -1.0 } else { 1.0 };
            let m = Mark {
                sign: Sign::Arc { from: -1.5 * side, sweep: 3.0 * side, tilt: 0.35 * side },
                at: mid,
                turn,
                size: reach,
                ink: thin(hot(ink, 1.7), 0.85),
                life: 0.24,
                ..Mark::default()
            };
            p.mark(m);
        }
        Strike::Jaws => {
            let size = 0.62 * l.grown + 0.4 * big;
            p.mark(Mark { sign: Sign::Jaws, at: to, turn, size, ink: [0.95, 0.85, 0.7, 1.0], life: 0.26, add: false, ..Mark::default() });
        }
        Strike::Smash => {
            let foot = feet + way * reach;
            dust(p, foot.with_y(p.floor), 0.9 * big.max(0.5), 7.0, DUST);
            sparks(p, at, way + Vec3::Y * 0.4, GOLD, 5.0, 4.0);
            shock(p, foot.with_y(p.floor), 1.1 * big.max(0.6), hex(0xFFE0B0));
            p.shake(at, 0.02 * big);
        }
        Strike::Kick => {
            p.mark(Mark {
                sign: Sign::Thrust,
                at: feet + Vec3::Y * 0.5,
                turn,
                size: reach + 0.5,
                ink: thin(hot(ink, 1.4), 0.8),
                life: 0.2,
                ..Mark::default()
            });
            dust(p, (feet + way * 0.4).with_y(p.floor), 0.5, 4.0, DUST);
        }
        Strike::Whip => {
            for side in [-1.0f32, 1.0] {
                p.mark(Mark {
                    sign: Sign::Arc { from: -1.2 * side, sweep: 2.4 * side, tilt: 0.7 * side },
                    at: mid,
                    turn,
                    size: feet.distance(to).clamp(1.2, 4.0),
                    ink: [0.18, 0.08, 0.42, 0.9],
                    age: if side > 0.0 { -0.08 } else { 0.0 },
                    life: 0.3,
                    add: false,
                    ..Mark::default()
                });
            }
        }
        Strike::Swell => {
            let foot = feet.with_y(p.floor);
            ring_of_dust(p, foot + way * 1.5, 4.2 * l.grown, FOAM);
            splash(p, foot + way * 2.0, 2.4 * l.grown, 34.0);
            p.shake(at, 0.22);
        }
        Strike::Shove => {
            p.mark(Mark {
                sign: Sign::Waves(0.7),
                at: mid,
                turn,
                size: reach + 0.6,
                ink: thin(hot(ink, 1.4), 0.8),
                life: 0.28,
                ..Mark::default()
            });
            glitter(p, mid + way * 0.7, 0.4, 3.0, ink);
        }
        Strike::Shout => {
            let size = feet.distance(to).clamp(1.5, 6.0);
            p.mark(Mark { sign: Sign::Waves(0.32), at, turn, size, ink: thin(hex(0xFFE9C0), 0.7), life: 0.42, ..Mark::default() });
        }
        Strike::Chime => {
            let size = 2.6 + big;
            p.mark(Mark { sign: Sign::Waves(3.2), at: mid, turn, size, ink: thin(hot(ink, 1.4), 0.8), life: 0.5, ..Mark::default() });
            glitter(p, at, 0.5, 6.0, ink);
        }
    }
}
