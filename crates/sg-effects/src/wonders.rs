//! What only one people can do, while it lasts: hook and Overtime, arms that hold, moulting, fusing, the sweeping beam.

use crate::{basics::*, hits::BOLT, life::*, looks::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{HZ, People, Unit, UnitId};
use sg_view::facing;

pub fn of_people(p: &mut Pool, stage: &Stage, looks: &Looks, bones: &mut Bones, id: UnitId, u: &Unit, l: &Look, feet: Vec3) {
    match l.people {
        People::Rig => rig(p, stage, looks, bones, id, u, l, feet),
        People::Brine => brine(p, stage, looks, bones, id, u, l, feet),
        People::Vit => vit(p, stage, looks, bones, id, u, l, feet),
    }
    if u.image_until.is_some() && u.player == stage.game.me {
        // Only its own player is told that it is a false one.
        p.rate(5.0, |r| rising(feet, l.wide, Form::Star, hot(VIOLET, 1.5), r));
    }
}

fn rig(p: &mut Pool, stage: &Stage, looks: &Looks, bones: &mut Bones, id: UnitId, u: &Unit, l: &Look, feet: Vec3) {
    if let Some((whom, _)) = u.rig.hook
        && let Some((v, at)) = stage.seen(whom)
    {
        let hand = stage.muzzle(looks, bones, id, Act::Special, Some(at)).unwrap_or(feet + Vec3::Y * l.tall * 0.6);
        let chest = stage.chest(looks, v);
        // The hook flies out first, then the cable is tight.
        let now = stage.game.sim.tick as f32 + stage.game.part;
        let flies = v.rig.drag.map_or(1.0, |d| {
            let begun = u.clip_from as f32;
            ((now - begun) / (d.from as f32 - begun).max(1.0)).clamp(0.0, 1.0)
        });
        let end = hand.lerp(chest, flies);
        p.mark(Mark {
            sign: Sign::Rope { to: end, sag: 0.5 * (1.0 - flies) },
            at: hand,
            size: 0.055,
            ink: [0.25, 0.27, 0.32, 1.0],
            life: 0.0,
            add: false,
            ..Mark::default()
        });
        for turn in 0..3 {
            let go = ahead(turn as f32 * 2.1) + Vec3::Y * 0.3;
            p.put(Bit {
                form: Form::Splinter,
                at: end,
                go,
                life: 0.0,
                size: 0.16,
                grow: 0.16,
                ink: GILT,
                end: GILT,
                add: false,
                turn: turn as f32,
                ..Bit::default()
            });
        }
        if flies >= 1.0 {
            p.floor = stage.ground(at);
            p.rate(24.0, |r| Bit {
                at: at + r.disc(0.5) + Vec3::Y * 0.1,
                go: r.dir() * 0.5 + Vec3::Y * 0.5,
                life: r.within(0.4, 0.9),
                size: 0.18,
                grow: 0.6,
                ink: DUST,
                end: clear(DUST),
                add: false,
                ..Bit::default()
            });
            sparks(p, hand, Vec3::Y, GOLD, 14.0 * p.dt, 2.6);
        }
    }
    if u.rig.folding.is_some() || u.rig.setting.is_some() {
        // Everything hisses while it folds or puts its legs down.
        steam(p, feet + Vec3::Y * 0.4, l.wide, 8.0 + 5.0 * l.wide, 0.7 + 0.2 * l.wide);
        if beats(p, id.0, 0.6) {
            dust(p, feet.with_y(p.floor), l.wide, 4.0, DUST);
        }
    }
    if u.rig.overtime {
        // Every valve is open.
        let top = feet + Vec3::Y * l.tall * 0.85;
        for i in 0..2 {
            let vent = top + ahead(u.born as f32 + i as f32 * 2.6) * l.wide * 0.55;
            steam(p, vent, 0.1, 20.0, 1.3);
        }
        p.rate(5.0, |r| rising(feet + Vec3::Y * l.tall * 0.3, l.wide, Form::Streak, hot(GOLD, 2.0), r));
        if beats(p, id.0, 0.45) {
            let at = feet + p.rand.disc(l.wide * 0.8) + Vec3::Y * l.tall * 0.5;
            sparks(p, at, Vec3::Y, EMBER, 8.0, 3.6);
        }
        p.lamp(top, EMBER, 0.8 + 0.3 * (p.now * 8.0).sin(), 6.0, 0.0);
    }
}

fn brine(p: &mut Pool, stage: &Stage, looks: &Looks, bones: &mut Bones, id: UnitId, u: &Unit, l: &Look, feet: Vec3) {
    if let Some((v, at)) = u.brine.grab.and_then(|(whom, _)| stage.seen(whom)) {
        // Arms wind round it.
        let hand = stage.muzzle(looks, bones, id, Act::B, Some(at)).unwrap_or(feet + Vec3::Y);
        let chest = stage.chest(looks, v);
        let wide = looks.of_unit(v).map_or(0.5, |l| l.wide);
        for i in 0..4 {
            let a = p.now * 2.0 + i as f32 * 1.57;
            let end = chest + ahead(a) * wide * 0.8 + Vec3::Y * 0.3 * (p.now * 3.0 + i as f32).sin();
            let from = hand + ahead(a) * 0.2;
            p.mark(Mark {
                sign: Sign::Rope { to: end, sag: -0.35 - 0.15 * (p.now * 4.0 + i as f32 * 1.3).sin() },
                at: from,
                size: 0.11,
                ink: [0.16, 0.06, 0.36, 1.0],
                life: 0.0,
                add: false,
                ..Mark::default()
            });
        }
    }
    if u.brine.moult.is_some() {
        // The old shell cracks and shines from within.
        let beat = 0.6 + 0.4 * (p.now * 9.0).sin();
        p.rate(16.0, |r| rising(feet, l.wide, Form::Star, hot([0.5, 1.0, 0.9, 1.0], 1.8), r));
        bubbles(p, feet + Vec3::Y * l.tall * 0.5, l.wide, 9.0 * p.dt, [0.6, 1.0, 0.95, 1.0]);
        p.mark(Mark { at: feet.with_y(p.floor), size: l.wide * 2.0, ink: thin(BOLT, 0.35 * beat), life: 0.0, ..Mark::default() });
        p.lamp(feet + Vec3::Y * l.tall, BOLT, 0.9 * beat, 5.0, 0.0);
    }
    if let Some((whom, _)) = u.brine.leaping {
        let goal = stage.seen(whom).map_or(feet, |v| v.1);
        let back = (feet - goal).normalize_or_zero();
        p.rate(40.0, |r| Bit {
            form: Form::Drop,
            at: feet + r.dir() * l.wide * 0.6 + Vec3::Y * l.tall * 0.4,
            go: back * 1.5 + r.dir() * 0.6,
            pull: 7.0,
            life: r.within(0.25, 0.6),
            size: 0.06,
            grow: 0.02,
            ink: [0.7, 1.0, 1.0, 0.85],
            end: [0.5, 0.9, 0.9, 0.3],
            add: false,
            ..Bit::default()
        });
    }
    if l.key == "angler" && u.set {
        // Only the lure is left above the ground.
        let sway = Vec3::new((p.now * 1.3 + id.0 as f32).sin(), 0.0, (p.now * 0.9).cos()) * 0.15;
        let at = feet + Vec3::Y * 0.9 + sway;
        let beat = 0.75 + 0.25 * (p.now * 3.0 + id.0 as f32).sin();
        p.put(Bit { at, life: 0.0, size: 0.35, ink: thin(hot(BOLT, 1.5), 0.8 * beat), ..Bit::default() });
        p.lamp(at, BOLT, 0.35 * beat, 3.0, 0.0);
    }
    if !u.brine.eggs.is_empty() && stage.game.sim.tide.level > 600 {
        bubbles(p, feet + Vec3::Y * 0.4, l.wide * 0.8, 8.0 * p.dt, [0.5, 1.0, 0.94, 1.0]);
    }
}

fn vit(p: &mut Pool, stage: &Stage, looks: &Looks, bones: &mut Bones, id: UnitId, u: &Unit, l: &Look, feet: Vec3) {
    let now = stage.game.sim.tick as f32 + stage.game.part;
    if let Some((into, parts)) = &u.vit.fusing {
        let c = l.ink();
        if let Some(until) = u.vit.melt {
            // The first leads: it draws the ribbons for all.
            if parts.first() == Some(&id) {
                let mut others =
                    parts.iter().rev().filter(|o| **o != id).filter_map(|o| stage.game.sim.units.get(*o)).filter_map(|o| looks.of(o.kind));
                let with = others.next().map_or(c, |l| l.ink());
                let high = looks.of(*into).map_or(l.tall, |l| l.tall);
                let at = stage.floor(u.vit.meet);
                let left = ((until as f32 - now) / (1.5 * HZ as f32)).clamp(0.0, 1.0);
                // Drawn anew each frame, at its own moment.
                let m = Mark {
                    sign: Sign::Melt { with, high },
                    at,
                    size: 0.7 + high * 0.3,
                    ink: c,
                    age: (1.0 - left) * 0.98,
                    life: 1.0,
                    ..Mark::default()
                };
                p.once(m);
                gather(p, at + Vec3::Y * high * 0.5, 26.0 * p.dt, if p.now.fract() < 0.5 { c } else { with }, 1.6 + high * 0.3);
                p.lamp(at + Vec3::Y * high * 0.6, mix(c, with, 0.5), 1.0 + 1.6 * (1.0 - left), 7.0, 0.0);
            }
        } else {
            // On the way to each other they are already drawn together.
            let to = stage.floor(u.vit.meet) + Vec3::Y * 0.8;
            let from = feet + Vec3::Y * l.tall * 0.5;
            p.rate(9.0, |r| {
                let life = r.within(0.5, 0.9);
                Bit {
                    form: Form::Star,
                    at: from + r.dir() * 0.3,
                    go: (to - from) / life * 0.8,
                    life,
                    size: 0.09,
                    grow: 0.03,
                    ink: hot(c, 1.8),
                    end: c,
                    ..Bit::default()
                }
            });
        }
    }
    if let Some(sweep) = &u.vit.sweep {
        let tick = stage.game.sim.tick;
        let part = stage.game.part;
        let turn = facing(sweep.beam(tick.saturating_sub(1))).slerp(facing(sweep.beam(tick)), part);
        let reach = stage.game.rules.ability(sg_contract::Ability::Sweep).map_or(14.0, |a| wide(a.reach)) + l.wide;
        let from = stage.muzzle(looks, bones, id, Act::Special, None).unwrap_or(feet + Vec3::Y * l.tall * 0.7);
        let end = feet + turn * Vec3::Z * reach;
        let end = end.with_y(stage.ground(end) + 0.1);
        if let Some((from, end)) = stage.clip(from, end) {
            // White in the middle, and all six colours round it.
            p.mark(Mark { sign: Sign::Ray { to: end }, at: from, size: 0.24, ink: hot(PORCELAIN, 2.4), life: 0.0, ..Mark::default() });
            let c = SIX[(p.now * 24.0) as usize % 6];
            p.mark(Mark {
                sign: Sign::Beam { to: end, wave: 0.3 },
                at: from,
                size: 0.1,
                ink: thin(hot(c, 1.6), 0.8),
                life: 0.0,
                ..Mark::default()
            });
            p.floor = end.y - 0.1;
            flames(p, end, Vec3::Y * 1.6, 0.4, 40.0 * p.dt, 0.4);
            sparks(p, end, Vec3::Y, c, 60.0 * p.dt, 5.0);
            p.lamp(end + Vec3::Y * 0.5, PORCELAIN, 2.2, 8.0, 0.0);
            p.shake(end, 0.5 * p.dt);
        }
    }
    if u.vit.charging.is_some() {
        let c = [0.6, 0.85, 1.0, 1.0];
        gather(p, feet + Vec3::Y * l.tall * 0.5, 30.0 * p.dt, c, 1.4);
        p.lamp(feet + Vec3::Y * l.tall * 0.5, c, 0.8, 4.0, 0.0);
    }
}
