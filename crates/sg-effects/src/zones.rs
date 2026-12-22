//! Areas that last: ink, poison, fire, flares, lights and domes; and the sea when it comes and goes.

use crate::{basics::*, looks::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{Ground, HZ, Zone, ZoneKind};
use sg_shape::{Ink, shade};
use sg_view::{TILE, place};

pub fn zones(p: &mut Pool, stage: &Stage) {
    for (id, z) in stage.game.sim.zones.iter() {
        let unit = z.of.filter(|_| matches!(z.kind, ZoneKind::Light | ZoneKind::Dome)).and_then(|u| stage.game.sim.units.get(u));
        if unit.is_some_and(|u| !stage.game.shows(u)) {
            continue;
        }
        let mut at = unit.map_or(place(z.at), |u| stage.feet(u));
        at.y = stage.ground(at);
        let r = wide(z.radius);
        if !stage.shows_round(at, r) {
            continue;
        }
        p.floor = at.y;
        let now = stage.game.sim.tick as f32 + stage.game.part;
        // Comes within a third of a second and goes in its last one.
        let begun = ((now - z.from as f32) / (0.35 * HZ as f32)).clamp(0.0, 1.0);
        let left = if unit.is_some() { 1.0 } else { ((z.until as f32 - now) / HZ as f32).clamp(0.0, 1.0) };
        zone(p, z, at, r, begun.min(left), id.0);
    }
}

fn zone(p: &mut Pool, z: &Zone, at: Vec3, r: f32, left: f32, seed: u32) {
    let (area, dt) = (r * r * left, p.dt);
    let floor = Mark { at, size: r, life: 0.0, seed: seed.wrapping_mul(2) + 3, ..Mark::default() };
    match z.kind {
        ZoneKind::Ink => {
            // Thick enough to hide in, with a violet edge.
            p.rate(1.5 + 1.1 * area, |r2| {
                let c: Ink = if r2.one() < 0.25 { [0.12, 0.05, 0.3, 0.6] } else { [0.022, 0.01, 0.06, 0.72] };
                cloud(at + r2.disc(r * 0.9) + Vec3::Y * r2.within(0.3, 1.6), 0.85, 1.7, c, r2)
            });
            p.mark(Mark { size: r * 1.15, ink: [0.02, 0.008, 0.06, 0.75 * left], add: false, ..floor });
            p.rate(0.35 * area, |r2| Bit {
                form: Form::Drop,
                at: at + r2.disc(r) + Vec3::Y * 1.2,
                go: Vec3::Y * r2.within(0.5, 1.6),
                pull: 6.0,
                life: 0.6,
                size: 0.07,
                grow: 0.04,
                ink: [0.04, 0.015, 0.12, 0.9],
                end: [0.04, 0.015, 0.12, 0.6],
                add: false,
                ..Bit::default()
            });
        }
        ZoneKind::Poison => {
            let c = hex(0x9DFF3C);
            p.rate(1.0 + 0.8 * area, |r2| {
                cloud(at + r2.disc(r * 0.9) + Vec3::Y * r2.within(0.2, 1.1), 0.6, 1.5, thin(shade(c, 0.4), 0.34), r2)
            });
            bubbles(p, at + Vec3::Y * 0.4, r * 0.75, (1.0 + 0.6 * area) * dt, c);
            p.mark(Mark { size: r * 1.1, ink: thin(shade(c, 0.22), 0.5 * left), add: false, ..floor });
            p.mark(Mark { size: r, ink: thin(c, 0.12 * left), ..floor });
        }
        ZoneKind::Fire => {
            flames(p, at + Vec3::Y * 0.1, Vec3::Y * 1.2, r * 0.7, (5.0 + 5.0 * area) * dt, 0.32);
            p.rate(2.0 + area, |r2| Bit {
                form: Form::Streak,
                at: at + r2.disc(r),
                go: Vec3::new(r2.both() * 0.5, r2.within(1.4, 3.2), r2.both() * 0.5),
                life: r2.within(0.5, 1.1),
                size: 0.035,
                ink: hot(GOLD, 2.6),
                end: EMBER,
                ..Bit::default()
            });
            let beat = 1.0 + 0.16 * (p.now * 11.0 + seed as f32).sin();
            p.mark(Mark { size: r * 1.35, ink: thin(EMBER, 0.32 * left * beat), ..floor });
            p.lamp(at + Vec3::Y * 0.8, FIRE, 1.1 * left * beat, r * 2.0 + 3.0, 0.0);
        }
        ZoneKind::Flare => {
            // A star on a small parachute of smoke; its light sways over the ground.
            let sway = Vec3::new((p.now * 0.9).sin(), 0.0, (p.now * 0.7).cos()) * 0.5;
            let high = at + Vec3::Y * (5.0 + left) + sway;
            let c = hex(0xFFD27A);
            let beat = 1.0 + 0.2 * (p.now * 17.0).sin();
            for (form, size, by) in [(Form::Star, 1.5, 2.4), (Form::Soft, 1.1, 1.6)] {
                p.put(Bit {
                    form,
                    at: high,
                    life: 0.0,
                    size: size * beat * left,
                    ink: thin(hot(c, by), 0.9),
                    turn: p.now,
                    ..Bit::default()
                });
            }
            p.rate(26.0 * left, |r2| Bit {
                form: Form::Streak,
                at: high,
                go: r2.dir() * 0.7,
                pull: 3.0,
                life: r2.within(0.5, 1.4),
                size: 0.04,
                grow: 0.01,
                ink: hot(GOLD, 2.4),
                end: EMBER,
                ..Bit::default()
            });
            p.rate(4.0, |r2| cloud(high + Vec3::Y * 0.4, 0.2, 1.6, [0.8, 0.6, 0.55, 0.3], r2));
            p.mark(Mark { at: at + sway, ink: thin(c, 0.14 * left), ..floor });
            p.lamp(high - Vec3::Y * 2.0, c, 2.2 * left * beat, r * 1.6, 0.0);
        }
        ZoneKind::Light => {
            let beat = 0.85 + 0.15 * (p.now * 2.0).sin();
            p.mark(Mark { size: r, ink: thin(GREEN, 0.13 * beat), ..floor });
            // Leaves of light that turn as they rise.
            p.rate(1.0 + 0.35 * area, |r2| Bit {
                form: Form::Pane,
                at: at + r2.disc(r) + Vec3::Y * 0.1,
                go: Vec3::Y * r2.within(0.3, 0.9) + r2.flat() * 0.2,
                life: r2.within(0.9, 1.8),
                size: 0.08,
                grow: 0.03,
                ink: thin(hot(GREEN, 1.2), 0.8),
                end: thin(GREEN, 0.4),
                add: false,
                turn: r2.one() * 6.0,
                spin: r2.both() * 4.0,
                ..Bit::default()
            });
        }
        ZoneKind::Dome => {
            p.mark(Mark { sign: Sign::Dome, ink: thin(hot([0.3, 0.55, 1.0, 1.0], 1.2), 0.8 * left), ..floor });
            p.lamp(at + Vec3::Y * 1.8, BLUE, 0.9 * left, r * 2.0, 0.0);
        }
    }
}
fn cloud(at: Vec3, size: f32, life: f32, ink: Ink, r: &mut Rand) -> Bit {
    Bit {
        at,
        go: r.flat() * 0.3 + Vec3::Y * 0.12,
        life: life * r.within(0.7, 1.3),
        size: size * r.within(0.5, 0.8),
        grow: size * 1.35,
        ink,
        end: clear(ink),
        add: false,
        spin: r.both() * 0.6,
        ..Bit::default()
    }
}

/// While the sea moves, foam runs along the edges of the basins, and here and there on their water.
pub fn sea(p: &mut Pool, stage: &Stage) {
    let game = stage.game;
    let level = game.sim.tide.level;
    let moves = level > 0 && level < 1000;
    if level <= 0 {
        return;
    }
    let tries = (if moves { 420.0 } else { 90.0 } * p.dt * p.rich) as usize + usize::from(p.rand.one() < 0.5);
    for _ in 0..tries {
        let at = stage.focus + p.rand.disc(stage.far * 0.8);
        let Some(t) = game.inside(at) else { continue };
        let map = game.map();
        let low = |x: i32, y: i32| map.at(x, y).and_then(|n| map.get(n)).is_some_and(|c| matches!(c.ground, Ground::Basin | Ground::Deep));
        let (x, y) = (i32::from(t.x), i32::from(t.y));
        if !low(x, y) || game.known(t) != 2 {
            continue;
        }
        let Some(high) = stage.water(at) else { continue };
        // The nearest dry side, if there is one.
        let shore = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().find(|(dx, dy)| !low(x + dx, y + dy));
        let Some((dx, dy)) = shore else {
            if p.rand.one() < 0.12 {
                p.mark(Mark {
                    sign: Sign::Ring(0.1),
                    at: at.with_y(high),
                    size: 0.8,
                    ink: thin(FOAM, 0.25),
                    life: 1.4,
                    add: false,
                    ..Mark::default()
                });
            }
            continue;
        };
        let middle = Vec3::new((x as f32 + 0.5) * TILE, high + 0.05, (y as f32 + 0.5) * TILE);
        let out = Vec3::new(dx as f32, 0.0, dy as f32);
        let along = Vec3::new(out.z, 0.0, out.x) * p.rand.both() * TILE * 0.5;
        let edge = middle + out * TILE * 0.42 + along;
        p.floor = high;
        let force = if moves { 1.0 } else { 0.45 };
        p.burst(2.5 * force, |r| Bit {
            at: edge + r.disc(0.35),
            go: -out * r.within(0.2, 0.7) + Vec3::Y * 0.1,
            life: r.within(0.6, 1.4),
            size: 0.14,
            grow: 0.5 * force,
            ink: thin(FOAM, 0.55 * force),
            end: clear(FOAM),
            add: false,
            ..Bit::default()
        });
        if moves {
            p.burst(2.0, |r| Bit {
                form: Form::Drop,
                at: edge,
                go: out * r.within(0.2, 1.2) + Vec3::Y * r.within(1.0, 3.2) + r.dir() * 0.4,
                pull: 9.0,
                life: r.within(0.3, 0.7),
                size: 0.055,
                grow: 0.02,
                ink: [0.8, 0.97, 1.0, 0.85],
                end: [0.6, 0.9, 0.95, 0.3],
                add: false,
                ..Bit::default()
            });
        }
    }
}
