//! What stands up, comes home and is cast: the pictures of single events that are larger than a spark.

use crate::{basics::*, events::shooter, flows::*, hits, hits::ACID, looks::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{Ability, Event, Good, KindId, People, Pos, ShotKind, UnitId};
use sg_shape::{Ink, shade};
use sg_view::{AIR, metres};

/// Steam or a cloud of something else that swells up.
pub fn puff(r: &mut Rand, at: Vec3, up: f32, ink: Ink) -> Bit {
    let size = r.within(0.15, 0.3);
    Bit {
        at: at + r.dir() * 0.2,
        go: r.flat() * r.within(0.2, 1.4) + Vec3::Y * up * r.within(0.4, 1.0),
        drag: 1.8,
        life: r.within(0.5, 1.1),
        size,
        grow: size * 3.6,
        ink,
        end: clear(ink),
        add: false,
        spin: r.both(),
        ..Bit::default()
    }
}

/// A site is staked out, a building is ready, somebody new steps out.
pub fn stands(p: &mut Pool, looks: &Looks, kind: KindId, at: Vec3, e: &Event) {
    let Some(l) = looks.of(kind) else { return };
    let r = l.wide;
    let c = match l.people {
        People::Rig => GOLD,
        People::Brine => hits::BOLT,
        People::Vit => l.ink(),
    };
    match e {
        Event::Placed { .. } => {
            hits::ring_of_dust(p, at, r * 1.1, DUST);
            crumbs(p, at + Vec3::Y * 0.2, 6.0 + 3.0 * r, SAND, 3.0, 0.1);
        }
        Event::Built { .. } => {
            hits::ring_of_dust(p, at, r * 1.4, DUST);
            shock(p, at, r * 2.0, c);
            p.lamp(at + Vec3::Y * l.tall, c, 1.6, 6.0 + r * 2.0, 0.7);
            match l.people {
                People::Rig => {
                    sparks(p, at + Vec3::Y * l.tall * 0.6, Vec3::Y, GOLD, 26.0, 6.0);
                    p.burst(12.0, |x| {
                        let from = at + x.disc(r) + Vec3::Y * l.tall * 0.4;
                        puff(x, from, 2.4, [0.92, 0.92, 0.95, 0.45])
                    });
                }
                People::Brine => {
                    splash(p, at, r, 24.0);
                    bubbles(p, at + Vec3::Y * l.tall * 0.5, r, 16.0, [0.6, 1.0, 0.95, 1.0]);
                }
                People::Vit => {
                    column(p, at, r * 0.8, l.tall + 3.0, c, 0.9);
                    p.burst(22.0, |x| rising(at, r, Form::Pane, hot(x.pick(l.inks), 1.5), x));
                }
            }
        }
        _ if l.building => {}
        _ => match l.people {
            People::Rig => p.burst(4.0, |x| puff(x, at + Vec3::Y * 0.3, 1.0, [0.9, 0.9, 0.92, 0.35])),
            People::Brine => splash(p, at, 0.4 + r * 0.4, 9.0),
            People::Vit => glitter(p, at + Vec3::Y * l.tall * 0.5, r, 8.0, c),
        },
    }
}

/// Boxes swing over on the crane of the Rigfolk; the others pour or shine it in.
pub fn brought(p: &mut Pool, people: People, good: Good, at: Vec3) {
    let c = if good == Good::Salt { SALT } else { hits::BOLT };
    if people == People::Rig {
        p.burst(2.0, |r| Bit {
            form: Form::Chunk,
            at: at + Vec3::Y * 1.1 + r.dir() * 0.2,
            go: r.flat() * 0.9 + Vec3::Y * 3.4,
            pull: 9.0,
            life: 0.8,
            size: 0.17,
            grow: 0.12,
            ink: [0.42, 0.25, 0.11, 1.0],
            end: [0.42, 0.25, 0.11, 1.0],
            add: false,
            turn: r.one() * 6.0,
            spin: r.both() * 2.0,
            ..Bit::default()
        });
    }
    p.burst(5.0, |r| rising(at + Vec3::Y * 0.6, 0.4, Form::Star, hot(c, 1.4), r));
    crumbs(p, at + Vec3::Y * 0.9, 4.0, shade(c, 0.9), 1.8, 0.05);
}

pub fn cast(fx: &mut Effects, stage: &Stage, bones: &mut Bones, a: Ability, unit: UnitId, to: Pos) {
    let Some(u) = shooter(stage, unit) else { return };
    let (feet, goal) = (stage.feet(u), stage.floor(to));
    let hand = stage.muzzle(&fx.looks, bones, unit, Act::Special, Some(goal)).unwrap_or(feet + Vec3::Y);
    if !stage.shows(feet) {
        return;
    }
    let Effects { pool: p, looks, flows, .. } = fx;
    let Some(l) = looks.of_unit(u) else { return };
    p.floor = stage.ground(feet);
    let ground = feet.with_y(p.floor);
    let flow = |what, size, life| Flow { to: goal, unit: Some(unit), kind: u.kind, ..Flow::new(what, hand, size, life) };
    match a {
        Ability::Hook => hits::leaves(p, ShotKind::Harpoon, hand, goal + Vec3::Y, GOLD, 1.3),
        Ability::Overtime => {
            let r = metres(3 * sg_contract::ONE);
            p.mark(Mark {
                sign: Sign::Waves(3.2),
                at: feet + Vec3::Y * 0.6,
                size: r,
                ink: thin(hot(GOLD, 1.4), 0.7),
                life: 0.6,
                ..Mark::default()
            });
            shock(p, ground, r, GOLD);
            p.burst(14.0, |x| {
                let from = feet + x.disc(r * 0.8) + Vec3::Y * 0.5;
                puff(x, from, 2.6, [0.92, 0.92, 0.95, 0.45])
            });
        }
        Ability::Flare => {
            flash(p, hand, GOLD, 0.7);
            flows.push(Flow { to: goal + Vec3::Y * (AIR + 3.0), ..flow(Flowing::Rocket, 1.0, 0.7) });
        }
        Ability::Ink => {
            flash(p, hand, VIOLET, 0.4);
            flows.push(flow(Flowing::Squirt, 1.0, 0.4));
        }
        Ability::Grab => {
            splash(p, goal, 0.9, 14.0);
            p.mark(Mark {
                sign: Sign::Waves(3.2),
                at: goal + Vec3::Y * 0.4,
                size: 1.6,
                ink: hot(VIOLET, 1.2),
                life: 0.4,
                ..Mark::default()
            });
        }
        Ability::Puff => {
            shock(p, ground, 3.0, ACID);
            p.burst(26.0, |r| {
                let from = feet + Vec3::Y * 0.7 + r.dir() * 0.4;
                puff(r, from, 1.4, thin(shade(ACID, 0.5), 0.5))
            });
            p.lamp(feet + Vec3::Y, ACID, 1.4, 6.0, 0.5);
        }
        Ability::Swallow => {
            let turn = turn_of(goal - feet);
            p.mark(Mark {
                sign: Sign::Jaws,
                at: goal + Vec3::Y * 0.8,
                turn,
                size: 2.2,
                ink: [0.95, 0.85, 0.7, 1.0],
                life: 0.45,
                add: false,
                ..Mark::default()
            });
            splash(p, goal, 1.8, 26.0);
            p.shake(goal, 0.2);
        }
        Ability::CallTide => {
            column(p, ground, l.wide * 0.6, 14.0, hits::BOLT, 2.2);
            shock(p, ground, 14.0, hits::BOLT);
            splash(p, ground, l.wide, 30.0);
            p.lamp(feet + Vec3::Y * l.tall, hits::BOLT, 3.0, 16.0, 2.0);
            p.shake(feet, 0.2);
        }
        Ability::Images => {
            panes(p, goal + Vec3::Y * 0.8, 16.0, &SIX, 2.2, 0.1);
            shock(p, goal, 2.0, PORCELAIN);
            glitter(p, hand, 0.4, 9.0, PORCELAIN);
        }
        Ability::Sweep => {
            flash(p, hand, PORCELAIN, 1.6);
            shock(p, ground, 3.4, PORCELAIN);
            for c in SIX {
                gather(p, hand, 6.0, c, 2.6);
            }
            p.shake(feet, 0.2);
        }
        // They have events of their own.
        Ability::Set | Ability::Pack | Ability::Blink | Ability::MirrorStep => {}
    }
}
