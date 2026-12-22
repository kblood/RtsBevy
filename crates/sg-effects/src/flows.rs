//! What goes on for a moment after an event and is fed each frame: cones of fire, houses that fall in, smouldering wrecks, fountains.

use crate::{basics::*, looks::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{KindId, People, UnitId};
use sg_shape::{Ink, shade};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flowing {
    /// Fire from a barrel to a place.
    Cone,
    /// A censer that is swung all the way round.
    Whirl,
    Smoulder,
    /// A building goes down.
    Collapse,
    /// Eggs burst, everybody jumps out.
    Fountain,
    /// Climbs in an arc and bursts into light.
    Rocket,
    /// Panes run along a line: a step through space.
    Trail,
    /// Drops of ink on their way.
    Squirt,
}
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    pub what: Flowing,
    pub at: Vec3,
    pub to: Vec3,
    pub unit: Option<UnitId>,
    pub kind: KindId,
    /// Metres.
    pub size: f32,
    pub ink: Ink,
    /// Under 0 it waits.
    pub age: f32,
    pub life: f32,
}
impl Flow {
    pub fn new(what: Flowing, at: Vec3, size: f32, life: f32) -> Flow {
        Flow { what, at, to: at, unit: None, kind: KindId(0), size, ink: [1.0; 4], age: 0.0, life }
    }
}

pub fn run(fx: &mut Effects, stage: &Stage, bones: &mut Bones) {
    let Effects { pool: p, looks, flows, .. } = fx;
    let looks = &*looks;
    flows.retain_mut(|f| {
        f.age += p.dt;
        if f.age < 0.0 {
            return true;
        }
        if f.age >= f.life {
            return false;
        }
        if stage.shows_round(f.at, f.size) || stage.shows(f.to) {
            p.floor = stage.ground(f.at);
            one(p, f, stage, looks, bones);
        }
        true
    });
}

fn one(p: &mut Pool, f: &mut Flow, stage: &Stage, looks: &Looks, bones: &mut Bones) {
    let t = (f.age / f.life).clamp(0.0, 1.0);
    let dt = p.dt;
    match f.what {
        Flowing::Cone => {
            if let Some(at) = f.unit.and_then(|u| stage.muzzle(looks, bones, u, Act::A, Some(f.to))) {
                f.at = at;
            }
            let go = (f.to - f.at) / 0.34;
            // The blue heart of a welding flame, then orange.
            p.rate(60.0, |r| Bit {
                form: Form::Flame,
                at: f.at + r.dir() * 0.04,
                go: go * r.within(0.35, 0.6),
                drag: 2.0,
                life: r.within(0.08, 0.16),
                size: 0.1,
                grow: 0.16,
                ink: [0.5, 1.2, 3.0, 0.9],
                end: [2.0, 0.8, 0.3, 0.3],
                ..Bit::default()
            });
            flames(p, f.at, go * 0.8, 0.07, 75.0 * dt, 0.3);
            p.lamp(f.at.lerp(f.to, 0.6), FIRE, 1.6, 5.0, 0.0);
        }
        Flowing::Whirl => {
            if let Some((_, feet)) = f.unit.and_then(|u| stage.seen(u)) {
                f.at = feet;
            }
            let a = turn_of(f.to - f.at) - 1.2 + t * TAU;
            for back in 0..3 {
                let out = ahead(a - back as f32 * 0.22);
                let at = f.at + out * f.size + Vec3::Y * 0.7;
                flames(p, at, ahead(a + TAU / 4.0) * 3.0, 0.2, 34.0 * dt, 0.42);
            }
            p.lamp(f.at + ahead(a) * f.size + Vec3::Y, FIRE, 1.8, 6.0, 0.0);
        }
        Flowing::Smoulder => {
            let left = 1.0 - t;
            smoke(p, f.at + Vec3::Y * f.size * 0.5, f.size * 0.35, (1.5 + 3.5 * left) * dt * 2.0, 0.25 + 0.22 * f.size);
            if t < 0.55 {
                flames(p, f.at + Vec3::Y * 0.3, Vec3::Y * 0.9, f.size * 0.35, 12.0 * left * f.size.min(2.5) * dt, 0.3);
                p.lamp(f.at + Vec3::Y * 0.6, FIRE, 0.7 * left, 5.0, 0.0);
            }
        }
        Flowing::Collapse => collapse(p, f, t, looks),
        Flowing::Fountain => {
            let left = 1.0 - t;
            p.rate(90.0 * left * f.size.sqrt(), |r| {
                let out = r.flat();
                Bit {
                    form: Form::Drop,
                    at: f.at + out * f.size * r.within(0.1, 0.7) + Vec3::Y * 0.2,
                    go: Vec3::Y * r.within(3.0, 6.5) + out * r.within(0.3, 1.6),
                    pull: 9.5,
                    life: r.within(0.6, 1.1),
                    size: r.within(0.05, 0.12),
                    grow: 0.04,
                    ink: [0.7, 1.0, 1.0, 0.9],
                    end: [0.4, 0.85, 0.85, 0.4],
                    add: false,
                    lands: true,
                    ..Bit::default()
                }
            });
            bubbles(p, f.at + Vec3::Y * 0.5, f.size * 0.6, 26.0 * left * dt, [0.5, 1.0, 0.94, 1.0]);
            p.lamp(f.at + Vec3::Y, [0.2, 1.0, 0.9, 1.0], 1.4 * left, 8.0, 0.0);
        }
        Flowing::Rocket => {
            let at = f.at.lerp(f.to, t) + Vec3::Y * 4.0 * t * (1.0 - t);
            p.rate(110.0, |r| Bit {
                form: Form::Streak,
                at: at + r.dir() * 0.08,
                go: r.dir() * 1.2 - Vec3::Y,
                pull: 3.0,
                life: r.within(0.25, 0.7),
                size: 0.045,
                grow: 0.01,
                ink: hot(GOLD, 2.6),
                end: EMBER,
                ..Bit::default()
            });
            p.lamp(at, GOLD, 1.6, 8.0, 0.0);
        }
        Flowing::Trail => {
            let at = f.at.lerp(f.to, ease(t));
            p.burst(160.0 * dt, |r| {
                let c = r.pick(&[VIOLET, [0.75, 0.6, 1.0, 1.0], PORCELAIN]);
                Bit {
                    form: if r.one() < 0.5 { Form::Pane } else { Form::Star },
                    at: at + Vec3::Y * r.within(0.2, f.size) + r.dir() * 0.25,
                    go: r.dir() * 0.7,
                    life: r.within(0.25, 0.7),
                    size: 0.12,
                    grow: 0.02,
                    ink: hot(c, 1.5),
                    end: c,
                    turn: r.one() * 6.0,
                    spin: r.both() * 9.0,
                    ..Bit::default()
                }
            });
        }
        Flowing::Squirt => {
            let at = f.at.lerp(f.to, t) + Vec3::Y * 3.0 * t * (1.0 - t);
            p.burst(70.0 * dt, |r| Bit {
                form: Form::Drop,
                at: at + r.dir() * 0.2,
                go: (f.to - f.at) * 0.4 + r.dir(),
                pull: 5.0,
                life: r.within(0.2, 0.5),
                size: r.within(0.08, 0.17),
                grow: 0.03,
                ink: [0.03, 0.012, 0.09, 0.95],
                end: [0.05, 0.02, 0.14, 0.6],
                add: false,
                ..Bit::default()
            });
        }
    }
}

/// A house of each people goes its own way: riveted plates and wheels, shell and foam, panes of glass.
fn collapse(p: &mut Pool, f: &Flow, t: f32, looks: &Looks) {
    let Some(l) = looks.of(f.kind) else { return };
    let (r, left, dt) = (f.size, 1.0 - t, p.dt);
    let high = l.tall * left;
    let area = r * r;
    let dust_ink = if l.people == People::Vit { [0.75, 0.75, 0.82, 0.3] } else { DUST };
    p.rate(9.0 * area.sqrt() * left + 4.0, |r2| {
        let out = r2.flat();
        let size = r2.within(0.3, 0.6) * (0.6 + r * 0.16);
        Bit {
            at: f.at + out * r * r2.within(0.5, 1.0) + Vec3::Y * r2.within(0.1, 0.6),
            go: out * r2.within(1.2, 3.0) + Vec3::Y * r2.within(0.3, 1.4),
            drag: 1.8,
            life: r2.within(0.8, 1.7),
            size,
            grow: size * 2.4,
            ink: thin(shade(dust_ink, r2.within(0.7, 1.15)), 0.4),
            end: clear(dust_ink),
            add: false,
            spin: r2.both() * 0.7,
            ..Bit::default()
        }
    });
    let spot = f.at + p.rand.disc(r * 0.8) + Vec3::Y * high * p.rand.one();
    match l.people {
        People::Rig => {
            let c = p.rand.pick(l.inks);
            crumbs(p, spot, 26.0 * left * dt, c, 4.0, 0.16);
            sparks(p, spot, Vec3::Y, GOLD, 40.0 * left * dt, 4.5);
            flames(p, spot, Vec3::Y * 1.4, 0.3, 30.0 * left * dt, 0.5);
        }
        People::Brine => {
            let c = p.rand.pick(l.inks);
            crumbs(p, spot, 18.0 * left * dt, c, 3.2, 0.15);
            bubbles(p, spot, 0.5, 30.0 * left * dt, [0.6, 1.0, 0.95, 1.0]);
            p.rate(50.0 * left, |r2| Bit {
                form: Form::Drop,
                at: spot + r2.dir() * 0.3,
                go: r2.flat() * 2.0 + Vec3::Y * r2.within(1.0, 4.0),
                pull: 9.5,
                life: r2.within(0.4, 0.9),
                size: 0.12,
                grow: 0.03,
                ink: [0.55, 0.9, 0.92, 0.9],
                end: [0.4, 0.8, 0.8, 0.4],
                add: false,
                ..Bit::default()
            });
        }
        People::Vit => {
            panes(p, spot, 90.0 * left * dt, l.inks, 3.4, 0.2);
            glitter(p, spot, 0.8, 20.0 * left * dt, PORCELAIN);
        }
    }
    if t < 0.6 {
        p.shake(f.at, 0.05 * r * dt * 6.0);
    }
}
