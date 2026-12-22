//! The end of somebody, as his people end: machines go up in smoke and lose their wheels, animals of the sea burst like a wave, glass breaks.

use crate::{basics::*, flows::*, hits, looks::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{KindId, People};
use sg_shape::shade;

/// `at`: on the ground below it; flyers fall from above.
pub fn fell(fx: &mut Effects, kind: KindId, at: Vec3, turn: f32, age: u8, wet: bool) {
    let Effects { pool: p, looks, flows, later, .. } = fx;
    let Some(l) = looks.of(kind) else { return };
    let size = (l.wide * 0.9 + l.tall * 0.25) * (1.0 + 0.15 * f32::from(age));
    let chest = at + Vec3::Y * (l.tall * 0.5 + if l.flies { sg_view::AIR * 0.8 } else { 0.0 });
    if l.building {
        flows.push(Flow { kind, ..Flow::new(Flowing::Collapse, at, l.wide, 1.5) });
        for i in 0..(l.wide * 1.5) as u32 {
            let spot = at + p.rand.disc(l.wide * 0.8) + Vec3::Y * l.tall * p.rand.within(0.1, 0.6);
            later.push((0.12 + 0.2 * i as f32 + 0.1 * p.rand.one(), Cue::Boom { at: spot, size: 0.6 + l.wide * 0.25, kind }));
        }
        hits::ring_of_dust(p, at, l.wide * 1.5, DUST);
        p.shake(at, 0.12 * l.wide);
        if l.people == People::Rig {
            flows.push(Flow { age: -1.0, ..Flow::new(Flowing::Smoulder, at, l.wide * 0.8, 7.0) });
            p.burst(3.0, |r| hits::wheel(r, at, 0.34, 3.5));
        }
        return;
    }
    match l.people {
        People::Rig if l.machine => {
            blast(p, chest - Vec3::Y * 0.4, size, 0.55 + size * 0.2);
            let c = p.rand.pick(l.inks);
            crumbs(p, chest, 4.0 + 4.0 * size, c, 4.4, 0.1 + 0.03 * size);
            crumbs(p, chest, 3.0 + 2.0 * size, IRON, 4.0, 0.1);
            let wheels = if matches!(l.key, "kettle" | "gull" | "dredger") { 1.2 } else { 2.4 };
            p.burst(wheels, |r| hits::wheel(r, chest, 0.16 + 0.07 * size, 3.4));
            flows.push(Flow::new(Flowing::Smoulder, at, size, 3.5 + size));
            if size > 2.5 {
                p.shake(at, 0.4);
                for i in 0..4 {
                    let spot = chest + p.rand.dir() * size * 0.7;
                    later.push((0.25 + 0.28 * i as f32, Cue::Boom { at: spot, size: 1.3, kind }));
                }
            }
        }
        People::Rig => {
            // The crew only leave their helmet and their boots.
            dust(p, at + Vec3::Y * 0.1, 0.6, 7.0, DUST);
            sparks(p, chest, Vec3::Y, GOLD, 5.0, 3.0);
            crumbs(p, chest, 2.5, hex(0xF07A2A), 2.6, 0.09);
            crumbs(p, chest, 2.0, IRON, 2.6, 0.07);
            p.burst(0.8, |r| hits::wheel(r, at, 0.09, 1.6));
        }
        People::Brine => {
            splash(p, at, 0.7 + size * 0.7, 12.0 + 12.0 * size);
            bubbles(p, chest, size * 0.5, 7.0 + 6.0 * size, [0.6, 1.0, 0.95, 1.0]);
            let c = p.rand.pick(l.inks);
            crumbs(p, chest, 3.0 + 2.0 * size, c, 3.0, 0.08 + 0.03 * size);
            // A damp spot stays for a while.
            p.mark(Mark { at, size: 0.8 + size * 0.8, ink: [0.02, 0.09, 0.1, 0.5], life: 3.0, add: false, ..Mark::default() });
            if size > 2.5 {
                hits::ring_of_dust(p, at, 5.0, FOAM);
                flows.push(Flow { kind, ..Flow::new(Flowing::Fountain, at, 2.6, 1.4) });
                p.shake(at, 0.45);
            }
        }
        People::Vit => {
            flash(p, chest, l.ink(), 0.7 + size * 0.5);
            panes(p, chest, 16.0 + 13.0 * size, l.inks, 3.4 + size * 0.6, 0.12 + 0.04 * size);
            glitter(p, chest, size * 0.6, 8.0 + 4.0 * size, l.ink());
            if size > 1.2 {
                shock(p, at, 0.8 + size * 0.7, l.ink());
            }
            p.lamp(chest, l.ink(), 1.0 + size * 0.4, 4.0 + size * 2.0, 0.4);
            if size > 2.0 {
                p.shake(at, 0.22);
            }
        }
    }
    if wet && l.people != People::Brine {
        splash(p, at, 0.6 + size * 0.5, 10.0);
    }
    if l.flies {
        // It comes down in a trail of its own.
        let c = shade(l.inks.first().copied().unwrap_or(SMOKE), 0.6);
        p.burst(14.0, |r| {
            let u = r.one();
            Bit {
                at: chest.lerp(at, u) + ahead(turn) * u * 1.4 + r.dir() * 0.3,
                go: Vec3::Y * 0.4,
                age: -0.5 * u,
                life: r.within(0.6, 1.2),
                size: 0.25,
                grow: 0.7,
                ink: thin(c, 0.4),
                end: clear(c),
                add: false,
                ..Bit::default()
            }
        });
    }
}

/// One more burst somewhere in what is falling down.
pub fn boom(p: &mut Pool, l: Option<&Look>, at: Vec3, size: f32) {
    let Some(l) = l else { return };
    match l.people {
        People::Rig => {
            flash(p, at, FIRE, size);
            flames(p, at, Vec3::Y * 2.0, size * 0.4, 9.0, size * 0.5);
            sparks(p, at, Vec3::Y, GOLD, 10.0, 6.0);
            smoke(p, at, size * 0.4, 4.0, size * 0.5);
            p.lamp(at, FIRE, 2.0, 8.0, 0.3);
        }
        People::Brine => {
            bubbles(p, at, size * 0.5, 9.0, [0.6, 1.0, 0.95, 1.0]);
            foam(p, at, size, 7.0);
        }
        People::Vit => {
            let c = p.rand.pick(l.inks);
            flash(p, at, c, size);
            panes(p, at, 14.0, l.inks, 4.0, 0.17);
            p.lamp(at, c, 1.6, 7.0, 0.3);
        }
    }
    p.shake(at, 0.05);
}
