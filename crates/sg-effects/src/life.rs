//! Small things that go on round everybody who is seen: dust under the feet, work, wounds, whatever weighs on or helps somebody.

use crate::{basics::*, hits::BOLT, looks::*, pool::*, stage::*};
use bevy::math::Vec3;
use sg_contract::{Affliction, Clip, Good, HZ, Order, People, Unit, UnitId};
use sg_shape::{Ink, shade};
use sg_view::place;

const BRASS: Ink = [1.0, 0.64, 0.2, 1.0];

pub fn all(fx: &mut Effects, stage: &Stage, bones: &mut Bones) {
    let Effects { pool: p, looks, .. } = fx;
    let looks = &*looks;
    let sim = &stage.game.sim;
    for (id, u) in sim.units.iter() {
        if !stage.game.shows(u) {
            continue;
        }
        let feet = stage.feet(u);
        let Some(l) = looks.of_unit(u) else { continue };
        if !stage.near(feet) {
            continue;
        }
        p.floor = stage.ground(feet);
        walks(p, stage, u, l, feet);
        if !u.ails.is_empty() {
            suffers(p, u, l, feet, sim.tick);
        }
        wounds(p, stage, u, l, feet);
        works(p, stage, looks, bones, id, u, l, feet);
        crate::wonders::of_people(p, stage, looks, bones, id, u, l, feet);
    }
    for (id, w) in sim.wrecks.iter() {
        let at = stage.floor(w.at);
        if !stage.shows(at) {
            continue;
        }
        p.floor = at.y;
        let size = looks.of(w.kind).map_or(1.0, |l| l.wide);
        let old = sim.tick.saturating_sub(w.since) as f32 / HZ as f32;
        let warm = (1.0 - old / 40.0).max(0.12);
        let at = at + Vec3::Y * size * 0.6;
        smoke(p, at, size * 0.3, 2.2 * warm * p.dt, 0.3 + 0.16 * size);
        if w.by.is_some() && beats(p, id.0, 0.4) {
            // Somebody bangs on it until it coughs.
            sparks(p, at, Vec3::Y, GOLD, 8.0, 3.4);
            p.burst(2.0, |r| Bit { go: Vec3::Y * 1.4 + r.dir() * 0.4, ..rising(at, size * 0.3, Form::Soft, thin(hot(GOLD, 1.0), 0.6), r) });
        }
    }
}

/// Once in so many seconds, each at its own moment.
pub fn beats(p: &Pool, nr: u32, every: f32) -> bool {
    p.dt > 0.0 && ((p.now / every + nr as f32 * 0.37).fract()) * every < p.dt
}

fn walks(p: &mut Pool, stage: &Stage, u: &Unit, l: &Look, feet: Vec3) {
    if l.flies || (u.was == u.at) {
        return;
    }
    let way = (place(u.at) - place(u.was)).normalize_or_zero();
    let foot = feet.with_y(p.floor) - way * l.wide * 0.7;
    let size = l.wide;
    if stage.water(feet).is_some() {
        // A wake on both sides, and drops.
        p.rate(5.0 + 5.0 * size, |r| {
            let side = Vec3::new(way.z, 0.0, -way.x) * if r.one() < 0.5 { 1.0 } else { -1.0 };
            Bit {
                at: foot + side * size * 0.7 + Vec3::Y * 0.06,
                go: side * r.within(0.3, 0.9),
                life: r.within(0.5, 1.1),
                size: 0.1 + 0.1 * size,
                grow: 0.3 + 0.25 * size,
                ink: thin(FOAM, 0.4),
                end: clear(FOAM),
                add: false,
                ..Bit::default()
            }
        });
        p.rate(3.0 + 4.0 * size, |r| water_drop(foot, size, r));
        p.rate(1.6, |r| Bit {
            form: Form::Ripple,
            at: foot + r.disc(size * 0.4) + Vec3::Y * 0.04,
            life: 1.1,
            size: 0.2 + 0.4 * size,
            grow: 0.9 + 1.1 * size,
            ink: thin(FOAM, 0.35),
            end: clear(FOAM),
            add: false,
            ..Bit::default()
        });
    } else if stage.is_damp(feet) {
        p.rate(2.0 + 3.0 * size, |r| water_drop(foot, size * 0.7, r));
    } else if l.people == People::Vit {
        // They glide: only a little light stays behind.
        p.rate(1.2, |r| Bit { go: r.dir() * 0.2, size: 0.05, ..rising(foot, size * 0.5, Form::Star, thin(hot(l.ink(), 1.4), 0.7), r) });
    } else {
        let much = if l.machine || l.building { 7.0 } else { 1.8 };
        p.rate(much * size, |r| {
            let puff = r.within(0.1, 0.2) * (0.6 + size * 0.7);
            Bit {
                at: foot + r.disc(size * 0.7) + Vec3::Y * 0.08,
                go: -way * r.within(0.1, 0.8) + r.dir() * 0.2 + Vec3::Y * 0.35,
                drag: 1.5,
                life: r.within(0.5, 1.2),
                size: puff,
                grow: puff * 3.2,
                ink: thin(shade(DUST, r.within(0.8, 1.15)), 0.26),
                end: clear(DUST),
                add: false,
                spin: r.both(),
                ..Bit::default()
            }
        });
    }
    if size > 1.5 && !l.building && beats(p, u.born, 0.9) {
        p.shake(feet, 0.018 * size);
        dust(p, foot, size * 0.8, 3.0, DUST);
    }
}
fn water_drop(at: Vec3, size: f32, r: &mut Rand) -> Bit {
    Bit {
        form: Form::Drop,
        at: at + r.disc(size * 0.6) + Vec3::Y * 0.05,
        go: r.flat() * 0.6 + Vec3::Y * r.within(0.8, 2.0),
        pull: 9.0,
        life: r.within(0.2, 0.45),
        size: 0.03 + 0.02 * size,
        grow: 0.015,
        ink: [0.7, 0.92, 1.0, 0.8],
        end: [0.5, 0.8, 0.85, 0.3],
        add: false,
        ..Bit::default()
    }
}

fn suffers(p: &mut Pool, u: &Unit, l: &Look, feet: Vec3, tick: u32) {
    let (wide, tall) = (l.wide, l.tall);
    for a in u.ails.iter().filter(|a| a.until > tick) {
        let body = |r: &mut Rand| feet + r.disc(wide * 0.8) + Vec3::Y * tall * r.within(0.2, 1.0);
        match a.what {
            Affliction::Burning => {
                let n = 6.0 + 5.0 * wide;
                flames(p, feet + Vec3::Y * tall * 0.4, Vec3::Y * 1.2, wide * 0.55, n * p.dt, 0.24);
                p.rate(5.0, |r| Bit {
                    form: Form::Streak,
                    at: body(r),
                    go: Vec3::new(r.both() * 0.4, r.within(1.0, 2.2), r.both() * 0.4),
                    life: r.within(0.4, 0.8),
                    size: 0.03,
                    ink: hot(GOLD, 2.4),
                    end: EMBER,
                    ..Bit::default()
                });
            }
            Affliction::Poisoned => p.rate(5.0, |r| {
                let c = hex(0x9DFF3C);
                Bit { form: Form::Bubble, add: false, ink: thin(c, 0.8), end: thin(c, 0.3), ..rising(body(r), 0.1, Form::Bubble, c, r) }
            }),
            Affliction::Slowed => p.rate(3.0, |r| water_drop(body(r), wide, r)),
            Affliction::Held => p.rate(3.0, |r| Bit { ink: [0.2, 0.08, 0.45, 0.8], add: false, ..water_drop(body(r), wide, r) }),
            Affliction::Stunned => {
                // Stars go round the head.
                let now = p.now;
                for i in 0..3 {
                    let at = feet + ahead(now * 4.0 + i as f32 * 2.1) * wide * 0.7 + Vec3::Y * (tall + 0.2);
                    p.put(Bit { form: Form::Star, at, life: 0.0, size: 0.2, ink: hot(GOLD, 2.0), ..Bit::default() });
                }
            }
            Affliction::Blinded => p.rate(5.0, |r| Bit {
                at: feet + r.dir() * wide * 0.5 + Vec3::Y * tall,
                life: 0.6,
                size: 0.16,
                grow: 0.3,
                ink: [0.02, 0.01, 0.06, 0.6],
                end: [0.02, 0.01, 0.06, 0.0],
                add: false,
                ..Bit::default()
            }),
            Affliction::Overtime => {
                steam(p, feet + Vec3::Y * tall * 0.9, wide * 0.4, 7.0, 1.0);
                p.rate(4.0, |r| rising(feet, wide, Form::Streak, hot(BRASS, 2.0), r));
            }
            Affliction::Mending => p.rate(3.0, |r| rising(feet, wide, Form::Plus, [0.35, 1.5, 0.5, 1.0], r)),
            Affliction::Revealed => p.rate(3.0, |r| rising(feet, wide, Form::Star, hot(BRASS, 1.4), r)),
            Affliction::Domed => {}
        }
    }
}
/// White, quick, straight up.
pub fn steam(p: &mut Pool, at: Vec3, spread: f32, a_second: f32, size: f32) {
    p.rate(a_second, |r| Bit {
        at: at + r.disc(spread),
        go: Vec3::Y * r.within(1.6, 3.0) + r.flat() * 0.3,
        drag: 1.2,
        life: r.within(0.5, 1.0),
        size: 0.12 * size,
        grow: 0.55 * size,
        ink: [0.92, 0.92, 0.95, 0.42],
        end: [0.92, 0.92, 0.95, 0.0],
        add: false,
        spin: r.both(),
        ..Bit::default()
    });
}

/// Who has little left shows it: smoke and fire, dripping, light that leaks out of cracks.
fn wounds(p: &mut Pool, stage: &Stage, u: &Unit, l: &Look, feet: Vec3) {
    let most = stage.game.rules.most_hp(u).max(1);
    let share = u.hp as f32 / most as f32;
    if share > 0.5 || !u.finished() || (l.people == People::Rig && !l.machine && !l.building) {
        return;
    }
    let bad = 1.0 - share * 2.0;
    let (n, size) = (0.4 + bad, l.wide);
    let top = feet + Vec3::Y * l.tall * 0.6;
    match l.people {
        People::Rig => {
            smoke(p, top, size * 0.5, (1.5 + size) * n * p.dt, 0.3 + 0.1 * size);
            if share < 0.3 {
                flames(p, top - Vec3::Y * l.tall * 0.2, Vec3::Y * 1.1, size * 0.5, (4.0 + 4.0 * size) * bad * p.dt, 0.24 + 0.05 * size);
                if l.building {
                    p.lamp(top, FIRE, 0.9 * bad, 6.0, 0.0);
                }
            }
        }
        People::Brine => p.rate((1.0 + size) * n, |r| water_drop(feet + r.disc(size * 0.7) + Vec3::Y * l.tall * 0.5, 1.0, r)),
        People::Vit => {
            p.rate((0.8 + size) * n, |r| {
                rising(feet + r.disc(size) + Vec3::Y * l.tall * r.one() * 0.7, 0.1, Form::Star, hot(l.ink(), 1.6), r)
            });
            if share < 0.3 {
                panes(p, top, 0.5 * size * p.dt, l.inks, 0.7, 0.08);
            }
        }
    }
}

fn works(p: &mut Pool, stage: &Stage, looks: &Looks, bones: &mut Bones, id: UnitId, u: &Unit, l: &Look, feet: Vec3) {
    let sim = &stage.game.sim;
    if let Some(site) = &u.base.site {
        return building(p, u, l, feet, site.by.is_some());
    }
    if u.harvest.working {
        let field = u.harvest.field.and_then(|f| sim.fields.get(f));
        let at = field.map(|f| stage.floor(f.middle()) + Vec3::Y * 0.6);
        match (l.people, at) {
            (People::Vit, Some(at)) if !l.building => beam_home(p, stage, looks, bones, id, u, l, at),
            (People::Rig, Some(at)) if field.is_some_and(|f| f.good == Good::Salt) => {
                // The crane breaks a lump out and swings it over.
                if beats(p, id.0, 0.8) {
                    let hand = stage.muzzle(looks, bones, id, Act::A, Some(at)).unwrap_or(at);
                    crumbs(p, hand, 4.0, SALT, 2.4, 0.09);
                    glitter(p, hand, 0.25, 3.0, SALT);
                    sparks(p, hand, Vec3::Y, SALT, 3.0, 2.0);
                }
            }
            (People::Brine, _) => salt_mist(p, feet, l.wide),
            _ => {}
        }
        return;
    }
    if u.clip != Clip::Work {
        return;
    }
    if l.building {
        busy(p, id, l, feet);
        return;
    }
    // Hammer and torch: at whatever it stands before.
    let goal = match u.order() {
        Some(Order::Mend(t) | Order::Help(t)) => Some(*t),
        _ => u.rig.tending,
    };
    let goal = goal.and_then(|t| sim.units.get(t)).map(|t| (stage.chest(looks, t), looks.of_unit(t).map_or(0.5, |l| l.wide)));
    let hand = stage.muzzle(looks, bones, id, Act::Special, goal.map(|g| g.0)).unwrap_or(feet + Vec3::Y);
    let spot = goal.map_or(hand, |(at, wide)| at + (hand - at).normalize_or(Vec3::Y) * wide * 0.8);
    if l.key == "torcher" {
        p.rate(40.0, |r| Bit {
            form: Form::Flame,
            at: hand,
            go: (spot - hand) * 5.0 + r.dir() * 0.3,
            life: r.within(0.08, 0.16),
            size: 0.09,
            grow: 0.05,
            ink: [0.5, 1.3, 3.0, 0.9],
            end: [0.9, 1.2, 2.0, 0.4],
            ..Bit::default()
        });
        p.rate(38.0, |r| Bit {
            form: Form::Streak,
            at: spot,
            go: (r.dir() + Vec3::Y * 0.7) * r.within(1.0, 3.4),
            pull: 9.0,
            life: r.within(0.2, 0.5),
            size: 0.03,
            grow: 0.01,
            ink: hot([0.9, 0.95, 1.0, 1.0], 2.6),
            end: hot(GOLD, 1.6),
            lands: true,
            ..Bit::default()
        });
        let beat = 0.8 + 0.4 * (p.now * 37.0).sin();
        p.lamp(spot, BOLT, 1.1 * beat, 4.0, 0.0);
    } else if beats(p, id.0, 0.55) {
        let c = if l.people == People::Vit { l.ink() } else { GOLD };
        sparks(p, spot, Vec3::Y, c, 8.0, 3.2);
        flash(p, spot, c, 0.3);
    }
}

/// Sites of each people.
fn building(p: &mut Pool, u: &Unit, l: &Look, feet: Vec3, worked: bool) {
    let r = l.wide;
    match l.people {
        People::Rig => {
            if worked {
                let nr = u.born;
                if beats(p, nr, 0.35) {
                    let at = feet + p.rand.disc(r) + Vec3::Y * l.tall * p.rand.within(0.1, 0.8);
                    sparks(p, at, Vec3::Y, GOLD, 9.0, 3.4);
                    flash(p, at, GOLD, 0.35);
                }
                p.rate(3.0 + r, |r2| dust_bit(r2, feet, r));
            }
        }
        People::Brine => {
            bubbles(p, feet + Vec3::Y * 0.3, r * 0.8, (3.0 + 4.0 * r) * p.dt, [0.5, 1.0, 0.94, 1.0]);
            p.rate(3.0 + 3.0 * r, |r2| water_drop(feet, r * 1.6, r2));
        }
        // Panes fly in from outside and join.
        People::Vit => p.rate(7.0 + 6.0 * r, |r2| {
            let to = feet + r2.disc(r * 0.8) + Vec3::Y * l.tall * r2.within(0.05, 0.9);
            let from = to + (r2.flat() + Vec3::Y * r2.within(0.1, 0.8)) * r2.within(1.5, 3.5);
            let life = r2.within(0.4, 0.8);
            let c = r2.pick(&SIX);
            Bit {
                form: Form::Pane,
                at: from,
                go: (to - from) / life,
                life,
                size: 0.2,
                grow: 0.12,
                ink: thin(hot(c, 1.2), 0.9),
                end: hot(c, 1.8),
                add: false,
                turn: r2.one() * 6.0,
                spin: r2.both() * 8.0,
                ..Bit::default()
            }
        }),
    }
}
fn dust_bit(r: &mut Rand, at: Vec3, radius: f32) -> Bit {
    let out = r.flat();
    Bit {
        at: at + out * radius + Vec3::Y * 0.1,
        go: out * 0.5 + Vec3::Y * 0.4,
        life: r.within(0.5, 1.0),
        size: 0.2,
        grow: 0.7,
        ink: DUST,
        end: clear(DUST),
        add: false,
        ..Bit::default()
    }
}

/// A Gleaner burns salt off: a hot beam from its lens, and a thin one that carries the light home.
fn beam_home(p: &mut Pool, stage: &Stage, looks: &Looks, bones: &mut Bones, id: UnitId, u: &Unit, l: &Look, field: Vec3) {
    let lens = stage.muzzle(looks, bones, id, Act::A, Some(field)).unwrap_or(field + Vec3::Y);
    let c = l.ink();
    let beat = 0.8 + 0.2 * (p.now * 9.0 + id.0 as f32).sin();
    p.mark(Mark {
        sign: Sign::Beam { to: field, wave: 0.02 },
        at: lens,
        size: 0.045,
        ink: thin(hot(c, 1.8), 0.85 * beat),
        life: 0.0,
        ..Mark::default()
    });
    p.rate(16.0, |r| {
        let pink = r.one() < 0.6;
        Bit {
            go: Vec3::Y * r.within(0.6, 1.6) + r.flat() * 0.5,
            ..rising(field, 0.3, if pink { Form::Star } else { Form::Soft }, hot(if pink { SALT } else { c }, 1.4), r)
        }
    });
    p.lamp(field, c, 0.55 * beat, 3.5, 0.0);
    let Some(home) = u.harvest.home.and_then(|h| stage.game.sim.units.get(h)).filter(|h| stage.game.shows(h)) else { return };
    let tall = looks.of(home.kind).map_or(3.0, |l| l.tall);
    let top = stage.feet(home) + Vec3::Y * tall * 0.75;
    p.mark(Mark { sign: Sign::Ray { to: top }, at: lens, size: 0.022, ink: thin(SALT, 0.35), life: 0.0, ..Mark::default() });
    // Grains of salt run along it.
    let far = lens.distance(top).max(0.5);
    for i in 0..3 {
        let t = (p.now * 5.0 / far + i as f32 / 3.0 + id.0 as f32 * 0.21).fract();
        p.put(Bit {
            form: Form::Star,
            at: lens.lerp(top, t),
            life: 0.0,
            size: 0.2,
            ink: thin(hot(SALT, 1.8), 0.9),
            turn: p.now * 4.0,
            ..Bit::default()
        });
    }
}
/// A Reef drinks: pink mist and small bubbles.
fn salt_mist(p: &mut Pool, feet: Vec3, size: f32) {
    bubbles(p, feet + Vec3::Y * 0.9, size * 0.4, 1.5 * p.dt, [1.0, 0.7, 0.8, 1.0]);
    p.rate(1.6, |r| Bit {
        add: false,
        ink: thin(SALT, 0.3),
        end: clear(SALT),
        size: 0.15,
        grow: 0.5,
        ..rising(feet, size, Form::Soft, SALT, r)
    });
}
/// A building that makes something.
fn busy(p: &mut Pool, id: UnitId, l: &Look, feet: Vec3) {
    match l.people {
        People::Rig => {
            if beats(p, id.0, 1.1) {
                let at = feet + p.rand.disc(l.wide * 0.6) + Vec3::Y * l.tall * 0.4;
                sparks(p, at, Vec3::Y, GOLD, 7.0, 3.0);
            }
            smoke(p, feet + Vec3::Y * l.tall * 0.9, 0.2, 1.2 * p.dt, 0.35);
        }
        People::Brine => bubbles(p, feet + Vec3::Y * l.tall * 0.4, l.wide * 0.6, 2.2 * p.dt, [0.5, 1.0, 0.94, 1.0]),
        People::Vit => p.rate(2.4, |r| {
            let c = r.pick(l.inks);
            rising(feet + Vec3::Y * l.tall * 0.3, l.wide * 0.6, Form::Star, hot(c, 1.6), r)
        }),
    }
}
