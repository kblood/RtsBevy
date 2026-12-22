//! The words from which all effects are put together.

use crate::pool::*;
use bevy::math::Vec3;
use sg_shape::{Ink, ink, shade};

/// Of the shore: dry sand, wet sand, chalk.
pub const DUST: Ink = [0.62, 0.5, 0.36, 0.3];
pub const SAND: Ink = [0.5, 0.38, 0.25, 1.0];
pub const STONE: Ink = [0.55, 0.52, 0.46, 1.0];
pub const FOAM: Ink = [0.85, 0.97, 1.0, 0.6];
pub const SALT: Ink = [1.0, 0.8, 0.84, 1.0];
pub const RUST: Ink = [0.42, 0.16, 0.06, 1.0];
pub const GOLD: Ink = [1.0, 0.62, 0.12, 1.0];
pub const IRON: Ink = [0.17, 0.19, 0.23, 1.0];
pub const FIRE: Ink = [2.6, 0.95, 0.18, 0.85];
pub const EMBER: Ink = [2.2, 0.5, 0.06, 0.9];
pub const SMOKE: Ink = [0.035, 0.03, 0.035, 0.5];
pub fn hex(rgb: u32) -> Ink {
    ink(rgb)
}
/// Bright enough for the glow to take it up.
pub fn hot(c: Ink, by: f32) -> Ink {
    shade(c, by)
}
/// Bright bits that fly off, mostly along `way`, and fall.
pub fn sparks(p: &mut Pool, at: Vec3, way: Vec3, c: Ink, n: f32, speed: f32) {
    p.burst(n, |r| Bit {
        form: Form::Streak,
        at: at + r.dir() * 0.06,
        go: (way * 0.8 + r.dir() + Vec3::Y * 0.35) * speed * r.within(0.35, 1.0),
        pull: 9.0,
        drag: 1.5,
        life: r.within(0.14, 0.38),
        size: r.within(0.016, 0.034),
        grow: 0.006,
        ink: pale(hot(c, 2.6), 0.5),
        end: hot(c, 1.2),
        lands: true,
        ..Bit::default()
    });
}
/// Soft light that swells and is gone.
pub fn flash(p: &mut Pool, at: Vec3, c: Ink, size: f32) {
    let b = Bit {
        at,
        life: 0.14,
        size: size * 0.6,
        grow: size * 0.9,
        ink: thin(pale(hot(c, 1.5), 0.3), 0.7),
        end: thin(c, 0.0),
        ..Bit::default()
    };
    p.put(b);
    let turn = p.rand.one() * 3.0;
    p.put(Bit { form: Form::Star, size: size * 0.95, grow: size * 0.3, life: 0.12, turn, ink: pale(hot(c, 2.2), 0.6), ..b });
}
/// The one moment of a blow: a short white star, a fan of long quick streaks onwards, a light. `way`: where the blow goes.
pub fn impact(p: &mut Pool, at: Vec3, way: Vec3, c: Ink, how: f32) {
    flash(p, at, c, 0.34 + 0.2 * how);
    p.burst(5.0 * how, |r| {
        let out = (way + r.dir() * 0.75).normalize_or(Vec3::Y);
        Bit {
            form: Form::Streak,
            at: at + out * 0.12,
            go: out * r.within(6.0, 11.0),
            drag: 7.0,
            life: r.within(0.1, 0.2),
            size: r.within(0.02, 0.036),
            grow: 0.006,
            ink: pale(hot(c, 3.0), 0.6),
            end: hot(c, 1.4),
            ..Bit::default()
        }
    });
    sparks(p, at, way, c, 3.0 * how, 3.4);
    p.lamp(at + Vec3::Y * 0.3, c, 0.8 * how, 4.0, 0.16);
}
/// A low roll of dust outwards.
pub fn dust(p: &mut Pool, at: Vec3, radius: f32, n: f32, c: Ink) {
    p.burst(n, |r| {
        let out = r.flat();
        let size = r.within(0.1, 0.2) * (0.7 + radius * 0.25);
        Bit {
            at: at + out * radius * r.within(0.1, 0.6) + Vec3::Y * r.within(0.05, 0.25),
            go: out * radius * r.within(0.8, 2.0) + Vec3::Y * r.within(0.2, 0.8),
            drag: 2.6,
            pull: -0.1,
            life: r.within(0.35, 0.8),
            size,
            grow: size * 2.3,
            ink: thin(shade(c, r.within(0.7, 1.25)), c[3] * r.within(0.6, 1.0)),
            end: clear(c),
            add: false,
            spin: r.both(),
            ..Bit::default()
        }
    });
}
/// Lumps that fly up, fall and bounce.
pub fn crumbs(p: &mut Pool, at: Vec3, n: f32, c: Ink, speed: f32, size: f32) {
    p.burst(n, |r| {
        // Many small ones, now and then a large one.
        let size = size * (0.35 + 0.75 * r.one().powi(2));
        Bit {
            form: Form::Chunk,
            at: at + r.dir() * 0.12,
            go: (r.flat() * r.within(0.3, 1.0) + Vec3::Y * r.within(0.6, 1.5)) * speed,
            pull: 11.0,
            life: r.within(0.45, 0.85),
            size,
            grow: size * 0.7,
            ink: shade(c, r.within(0.7, 1.35)),
            end: c,
            add: false,
            turn: r.one() * 6.0,
            spin: r.both() * 14.0,
            lands: true,
            ..Bit::default()
        }
    });
}
/// Splinters of coloured glass that burst, fall and skitter over the ground.
pub fn panes(p: &mut Pool, at: Vec3, n: f32, inks: &[Ink], speed: f32, size: f32) {
    p.burst(n, |r| {
        let c = r.pick(inks);
        Bit {
            form: Form::Pane,
            at: at + r.dir() * size * 2.0,
            go: (r.flat() * r.within(0.3, 1.2) + Vec3::Y * r.within(0.3, 1.3)) * speed,
            pull: 9.5,
            life: r.within(0.7, 1.7),
            size: size * r.within(0.45, 1.0),
            grow: size * 0.6,
            ink: thin(hot(c, 1.3), 0.95),
            end: thin(c, 0.9),
            add: false,
            turn: r.one() * 6.0,
            spin: r.both() * 13.0,
            lands: true,
            ..Bit::default()
        }
    });
}
/// Drops that jump up and fall back, with foam at the foot.
pub fn splash(p: &mut Pool, at: Vec3, size: f32, n: f32) {
    p.burst(n, |r| Bit {
        form: Form::Drop,
        at: at + r.disc(size * 0.4),
        go: r.flat() * r.within(0.4, 1.4) * size.sqrt() + Vec3::Y * r.within(1.6, 4.2) * size.sqrt(),
        pull: 9.5,
        life: r.within(0.35, 0.75),
        size: r.within(0.03, 0.07) * (1.0 + size * 0.3),
        grow: 0.02,
        ink: [0.75, 0.95, 1.0, 0.8],
        end: [0.4, 0.75, 0.8, 0.3],
        add: false,
        ..Bit::default()
    });
    foam(p, at, size, n * 0.35);
}
/// White froth that spreads on water.
pub fn foam(p: &mut Pool, at: Vec3, size: f32, n: f32) {
    p.burst(n, |r| {
        let out = r.flat();
        Bit {
            at: at + out * size * r.within(0.2, 0.7) + Vec3::Y * 0.08,
            go: out * size * r.within(0.4, 1.0),
            drag: 2.5,
            life: r.within(0.5, 1.1),
            size: size * r.within(0.1, 0.22),
            grow: size * 0.3,
            ink: FOAM,
            end: clear(FOAM),
            add: false,
            ..Bit::default()
        }
    });
    p.mark(Mark { sign: Sign::Ring(0.18), at, size: size * 1.2, ink: thin(FOAM, 0.4), life: 0.7, add: false, ..Mark::default() });
}
/// Bubbles that rise, sway and pop.
pub fn bubbles(p: &mut Pool, at: Vec3, spread: f32, n: f32, c: Ink) {
    p.burst(n, |r| {
        let size = r.within(0.06, 0.17);
        Bit {
            form: Form::Bubble,
            at: at + r.dir() * spread,
            go: Vec3::Y * r.within(0.5, 1.4) + r.flat() * r.within(0.1, 0.6),
            pull: -0.4,
            drag: 0.5,
            age: -0.25 * r.one(),
            life: r.within(0.5, 1.3),
            size: size * 0.7,
            grow: size,
            ink: thin(pale(c, 0.35), 0.85),
            end: thin(pale(c, 0.6), 0.9),
            add: false,
            ..Bit::default()
        }
    });
}
/// Signs that rise from somebody who is mended or cheered.
pub fn rising(at: Vec3, spread: f32, form: Form, c: Ink, r: &mut Rand) -> Bit {
    Bit {
        form,
        at: at + r.disc(spread) + Vec3::Y * r.within(0.2, 1.0),
        go: Vec3::Y * r.within(0.6, 1.3),
        life: r.within(0.6, 1.1),
        size: 0.09,
        grow: 0.05,
        ink: c,
        end: c,
        spin: r.both(),
        ..Bit::default()
    }
}
/// Small stars that hang, drift upwards and twinkle.
pub fn glitter(p: &mut Pool, at: Vec3, spread: f32, n: f32, c: Ink) {
    p.burst(n, |r| Bit {
        form: if r.one() < 0.6 { Form::Star } else { Form::Soft },
        at: at + r.dir() * spread,
        go: Vec3::Y * r.within(0.2, 0.9) + r.flat() * 0.2,
        drag: 0.6,
        age: -0.2 * r.one(),
        life: r.within(0.3, 0.65),
        size: r.within(0.05, 0.12),
        grow: 0.02,
        ink: pale(hot(c, 1.9), 0.3),
        end: hot(c, 1.0),
        spin: r.both() * 3.0,
        ..Bit::default()
    });
}
/// Fire that leaves a place with a speed; smoke now and then.
pub fn flames(p: &mut Pool, at: Vec3, go: Vec3, spread: f32, n: f32, size: f32) {
    p.burst(n, |r| Bit {
        at: at + r.dir() * spread,
        go: go * r.within(0.7, 1.15) + r.dir() * go.length() * 0.12 + Vec3::Y * 0.3,
        drag: 1.2,
        pull: -2.2,
        form: Form::Flame,
        life: r.within(0.22, 0.48),
        size: size * r.within(0.45, 0.75),
        grow: size * r.within(0.8, 1.3),
        ink: FIRE,
        end: [0.9, 0.07, 0.01, 0.1],
        spin: r.both() * 4.0,
        ..Bit::default()
    });
    smoke(p, at + go * 0.3 + Vec3::Y * 0.4, spread + 0.2, n * 0.18, size);
}
pub fn smoke(p: &mut Pool, at: Vec3, spread: f32, n: f32, size: f32) {
    p.burst(n, |r| Bit {
        at: at + r.dir() * spread,
        go: Vec3::Y * r.within(0.5, 1.2) + r.flat() * 0.3,
        drag: 0.7,
        life: r.within(0.5, 1.1),
        size: size * 0.6,
        grow: size * 1.7,
        ink: SMOKE,
        end: thin(SMOKE, 0.0),
        add: false,
        spin: r.both(),
        ..Bit::default()
    });
}
/// A soft cloud of any colour that keeps its place.
pub fn mist(p: &mut Pool, at: Vec3, radius: f32, n: f32, c: Ink, size: f32) {
    p.burst(n, |r| Bit {
        at: at + r.disc(radius) + Vec3::Y * r.within(0.1, 0.7),
        go: r.flat() * 0.25 + Vec3::Y * 0.12,
        life: r.within(0.6, 1.2),
        size: size * r.within(0.5, 0.9),
        grow: size * 1.5,
        ink: c,
        end: clear(c),
        add: false,
        spin: r.both() * 0.8,
        ..Bit::default()
    });
}
/// A ring that runs over the ground, with a second one after it.
pub fn shock(p: &mut Pool, at: Vec3, radius: f32, c: Ink) {
    let m = Mark { sign: Sign::Ring(0.35), at, size: radius, ink: thin(hot(c, 1.5), 0.8), life: 0.34, ..Mark::default() };
    p.mark(m);
    p.mark(Mark { age: -0.07, sign: Sign::Ring(0.12), size: radius * 0.75, ink: thin(pale(c, 0.4), 0.35), ..m });
}
pub fn disc(p: &mut Pool, at: Vec3, radius: f32, c: Ink, life: f32) {
    p.mark(Mark { at, size: radius, ink: c, life, ..Mark::default() });
}
pub fn column(p: &mut Pool, at: Vec3, wide: f32, high: f32, c: Ink, life: f32) {
    p.mark(Mark { sign: Sign::Column(high), at, size: wide, ink: thin(hot(c, 1.2), 0.45), life, ..Mark::default() });
}
/// Bits that run together into a place: a blow gathers strength.
pub fn gather(p: &mut Pool, at: Vec3, n: f32, c: Ink, far: f32) {
    p.burst(n, |r| {
        let (from, life) = (r.dir() * far * r.within(0.6, 1.0), r.within(0.2, 0.4));
        Bit {
            at: at + from,
            go: -from / life,
            life,
            size: 0.02,
            grow: r.within(0.05, 0.11),
            ink: thin(hot(c, 1.4), 0.3),
            end: pale(hot(c, 2.0), 0.3),
            ..Bit::default()
        }
    });
}
/// Fire, stones, smoke and light: a burst.
pub fn blast(p: &mut Pool, at: Vec3, radius: f32, how: f32) {
    let up = at + Vec3::Y * 0.4;
    flash(p, up, FIRE, radius * 0.9);
    p.burst(26.0 * how, |r| Bit {
        at: up + r.dir() * 0.2,
        go: (r.dir() + Vec3::Y * 0.4) * radius * r.within(1.5, 4.0),
        drag: 4.5,
        pull: -1.5,
        form: Form::Flame,
        life: r.within(0.2, 0.46),
        size: radius * 0.14,
        grow: radius * r.within(0.2, 0.36),
        ink: FIRE,
        end: [0.8, 0.06, 0.01, 0.05],
        spin: r.both() * 3.0,
        ..Bit::default()
    });
    sparks(p, up, Vec3::Y, GOLD, 16.0 * how, radius * 3.5);
    crumbs(p, at + Vec3::Y * 0.2, 9.0 * how, SAND, 3.2, 0.1);
    dust(p, at, radius, 7.0 * how, DUST);
    smoke(p, up, radius * 0.4, 9.0 * how, radius * 0.35);
    shock(p, at, radius * 1.3, FIRE);
    p.mark(Mark { sign: Sign::Cracks, at, size: radius * 0.9, ink: EMBER, life: 1.1, ..Mark::default() });
    p.lamp(up + Vec3::Y * 0.6, hex(0xFF9A40), 3.0 * how, radius * 3.5 + 2.0, 0.5);
    p.shake(at, 0.16 * how);
}
