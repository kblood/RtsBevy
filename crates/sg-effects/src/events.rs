//! Every event of the simulation that has something to show, and what of it comes a moment later.

use crate::{basics::*, falls, feats::*, flows::*, hits, looks::*, pool::*, stage::*};
use bevy::prelude::*;
use sg_contract::{Event, Focus, Good, People, PlayerId, Pos, ShotKind, Unit, UnitId};
use sg_view::{Game, Mode, Rig, metres, place};

pub fn hear(game: Res<Game>, mode: Res<Mode>, rig: Res<Rig>, mut bones: Bones, mut fx: ResMut<Effects>) {
    if *mode == Mode::Title {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let fx = &mut *fx;
    // From where the last shot came, for the hits that are told right after it.
    let mut way = Vec3::Z;
    for e in &game.events {
        one(fx, &stage, &mut bones, e, &mut way);
    }
    let dt = fx.pool.dt;
    let mut nr = 0;
    while nr < fx.later.len() {
        fx.later[nr].0 -= dt;
        if fx.later[nr].0 > 0.0 {
            nr += 1;
            continue;
        }
        let (_, cue) = fx.later.swap_remove(nr);
        match cue {
            Cue::Barrel { unit, act, shot, to } => barrel(fx, &stage, &mut bones, unit, act, shot, to, true),
            Cue::Boom { at, size, kind } => {
                if stage.shows(at) {
                    fx.pool.floor = stage.ground(at);
                    falls::boom(&mut fx.pool, fx.looks.of(kind), at, size);
                }
            }
        }
    }
}

fn one(fx: &mut Effects, stage: &Stage, bones: &mut Bones, e: &Event, way: &mut Vec3) {
    let game = stage.game;
    match *e {
        Event::Shot { unit, shot, from, to, high, id, .. } => {
            let goal = body_at(stage, &fx.looks, to).unwrap_or_else(|| stage.goal(to, high));
            *way = (goal - stage.floor(from)).normalize_or(Vec3::Z);
            let act = stage.act(unit);
            // Those under way get their body and tail in `shots.rs`.
            if id.is_none() {
                at_once(fx, stage, bones, unit, act, shot, goal);
            }
            barrel(fx, stage, bones, unit, act, shot, goal, false);
        }
        Event::Jump { shot, from, to } => {
            // The sweeping beam is drawn from its state, frame by frame.
            if shot == ShotKind::Beam && game.sim.units.iter().any(|(_, u)| u.vit.sweep.is_some() && (u.at == from || u.was == from)) {
                return;
            }
            let a = body_at(stage, &fx.looks, from).unwrap_or_else(|| stage.goal(from, false));
            let b = body_at(stage, &fx.looks, to).unwrap_or_else(|| stage.goal(to, false));
            if let Some((a, b)) = stage.clip(a, b) {
                fx.pool.floor = stage.ground(b);
                hits::line(&mut fx.pool, shot, a, b, if shot == ShotKind::Lightning { hits::BOLT } else { PORCELAIN }, 0.85);
                if shot != ShotKind::Lightning {
                    flash(&mut fx.pool, a, PORCELAIN, 0.5);
                }
            }
        }
        Event::Hit { shot, at, high, splash, on, damage, shield } => hit(fx, stage, *way, shot, at, high, splash, on, damage, shield),
        Event::Fell { kind, at, face, age, .. } => {
            let at = stage.floor(at);
            if stage.shows_round(at, 3.0) {
                fx.pool.floor = at.y;
                falls::fell(fx, kind, at, turn_of(place(face)), age, stage.water(at).is_some());
            }
        }
        Event::TornDown { kind, at, .. } => {
            let at = stage.floor(at);
            let Some(l) = fx.looks.of(kind).filter(|l| stage.shows_round(at, l.wide)) else { return };
            fx.pool.floor = at.y;
            hits::ring_of_dust(&mut fx.pool, at, l.wide * 1.3, DUST);
            fx.flows.push(Flow { kind, ..Flow::new(Flowing::Collapse, at, l.wide, 0.9) });
        }
        Event::Placed { kind, at, .. } | Event::Built { kind, at, .. } | Event::Made { kind, at, .. } => {
            let at = stage.floor(at);
            if stage.shows_round(at, 3.0) {
                fx.pool.floor = at.y;
                stands(&mut fx.pool, &fx.looks, kind, at, e);
            }
        }
        Event::Brought { player, good, at, .. } => {
            let at = stage.floor(at);
            if stage.shows(at) {
                fx.pool.floor = at.y;
                brought(&mut fx.pool, people(game, player), good, at);
            }
        }
        Event::Empty { at, good } => {
            let at = stage.floor(at);
            if stage.shows(at) {
                fx.pool.floor = at.y;
                let c = if good == Good::Salt { SALT } else { hits::BOLT };
                hits::ring_of_dust(&mut fx.pool, at, 1.6, pale(DUST, 0.3));
                crumbs(&mut fx.pool, at + Vec3::Y * 0.3, 14.0, c, 3.0, 0.1);
                glitter(&mut fx.pool, at + Vec3::Y * 0.5, 1.0, 9.0, c);
            }
        }
        Event::Bailed { at, crew, .. } => {
            let at = stage.floor(at);
            if stage.shows(at) {
                let p = &mut fx.pool;
                p.floor = at.y;
                p.burst(8.0, |r| puff(r, at + Vec3::Y * 1.2, 1.6, [0.9, 0.9, 0.92, 0.45]));
                dust(p, at, 1.0, 3.0 * f32::from(crew), DUST);
            }
        }
        Event::Wrecked { at, .. } => {
            let at = stage.floor(at);
            if stage.shows(at) {
                fx.pool.floor = at.y;
                dust(&mut fx.pool, at, 1.4, 8.0, DUST);
            }
        }
        Event::Restarted { at, .. } => {
            // It coughs, spits a black cloud and runs again.
            let at = stage.floor(at);
            if stage.shows(at) {
                let p = &mut fx.pool;
                p.floor = at.y;
                smoke(p, at + Vec3::Y * 1.4, 0.3, 8.0, 0.5);
                sparks(p, at + Vec3::Y, Vec3::Y, GOLD, 16.0, 4.5);
                shock(p, at, 1.8, GOLD);
                p.burst(9.0, |r| rising(at, 1.2, Form::Plus, [0.35, 1.5, 0.5, 1.0], r));
            }
        }
        Event::Packed { unit, .. } => {
            if let Some((u, at)) = stage.seen(unit) {
                let wide = metres(u.radius);
                let p = &mut fx.pool;
                p.floor = stage.ground(at);
                hits::ring_of_dust(p, at, wide * 1.4, DUST);
                p.burst(10.0 + 4.0 * wide, |r| {
                    let from = at + r.disc(wide) + Vec3::Y * 0.6;
                    puff(r, from, 1.8, [0.92, 0.92, 0.95, 0.45])
                });
                p.shake(at, 0.05 * wide);
            }
        }
        Event::Hatched { at, much, .. } => {
            let at = stage.floor(at);
            if stage.shows(at) {
                let size = 0.8 + 0.2 * f32::from(much.min(8));
                let p = &mut fx.pool;
                p.floor = at.y;
                splash(p, at, size, 22.0);
                shock(p, at, size * 1.8, hits::BOLT);
                crumbs(p, at + Vec3::Y * 0.3, 8.0, [0.95, 0.6, 0.5, 1.0], 3.6, 0.08);
                fx.flows.push(Flow::new(Flowing::Fountain, at, size, 1.5));
            }
        }
        Event::Moulted { unit, age, .. } => {
            if let Some((u, at)) = stage.seen(unit) {
                let Some(l) = fx.looks.of(u.kind) else { return };
                let size = l.wide * (1.0 + 0.3 * f32::from(age));
                let p = &mut fx.pool;
                p.floor = stage.ground(at);
                // Pieces of the old shell lie about.
                for c in l.inks {
                    crumbs(p, at + Vec3::Y * l.tall * 0.5, 5.0 + 3.0 * size, *c, 3.2, 0.07 + 0.04 * size);
                }
                flash(p, at + Vec3::Y * l.tall * 0.5, hits::BOLT, size * 1.3);
                shock(p, at, size * 2.4, hits::BOLT);
                splash(p, at, size, 12.0);
                p.lamp(at + Vec3::Y, hits::BOLT, 1.6, 7.0, 0.5);
            }
        }
        Event::Fused { kind, at, .. } => {
            let at = stage.floor(at);
            let Some(l) = fx.looks.of(kind).filter(|_| stage.shows(at)) else { return };
            let p = &mut fx.pool;
            p.floor = at.y;
            let c = l.ink();
            flash(p, at + Vec3::Y * l.tall * 0.5, PORCELAIN, l.tall * 0.9);
            column(p, at, l.wide * 1.2, 5.0 + l.tall, c, 0.9);
            shock(p, at, l.wide * 3.0, c);
            for i in 0..3 {
                let c = l.inks[i % l.inks.len()];
                p.burst(12.0, |r| rising(at + r.disc(l.wide), 0.3, Form::Pane, hot(c, 1.6), r));
            }
            p.lamp(at + Vec3::Y * l.tall, c, 3.0, 11.0, 0.8);
            p.shake(at, 0.08 * l.tall);
        }
        Event::Shattered { kind, at, .. } => {
            let at = stage.floor(at);
            let Some(l) = fx.looks.of(kind).filter(|_| stage.shows(at)) else { return };
            let p = &mut fx.pool;
            p.floor = at.y;
            // What is left of it glitters on the ground and may become whole again.
            p.mark(Mark { at, size: l.wide * 2.2, ink: thin(l.ink(), 0.5), life: 1.6, ..Mark::default() });
            glitter(p, at + Vec3::Y * 0.4, l.wide, 12.0, l.ink());
        }
        Event::Focused { player, on } => {
            let c = match on {
                Focus::Kiln => ORANGE,
                Focus::Ward => BLUE,
                Focus::Edge => RED,
            };
            for (_, u) in game.sim.units.iter().filter(|(_, u)| u.player == player && game.rules.kind(u.kind).main && game.shows(u)) {
                let at = stage.feet(u);
                let Some(l) = fx.looks.of(u.kind).filter(|_| stage.near(at)) else { continue };
                let p = &mut fx.pool;
                p.floor = stage.ground(at);
                column(p, at + Vec3::Y * l.tall * 0.8, l.wide * 0.4, 7.0, c, 1.4);
                shock(p, at, l.wide * 2.5, c);
                p.burst(18.0, |r| rising(at + Vec3::Y * l.tall * 0.4, l.wide, Form::Star, hot(c, 1.8), r));
                p.lamp(at + Vec3::Y * l.tall, c, 2.4, 14.0, 1.2);
            }
        }
        Event::Stepped { from, to, player } => {
            // An unseen enemy stays unseen.
            let open = !game.sim.enemies(game.me, player) || game.sim.units.iter().any(|(_, u)| u.at == to && game.shows(u));
            if !open {
                return;
            }
            let (a, b) = (stage.floor(from), stage.floor(to));
            for at in [a, b] {
                if stage.shows(at) {
                    let p = &mut fx.pool;
                    p.floor = at.y;
                    panes(p, at + Vec3::Y * 0.9, 10.0, &[VIOLET, PORCELAIN], 2.4, 0.1);
                    flash(p, at + Vec3::Y * 0.9, VIOLET, 0.9);
                    p.mark(Mark {
                        sign: Sign::Ring(0.2),
                        at: at + Vec3::Y * 0.1,
                        size: 1.4,
                        ink: hot(VIOLET, 1.8),
                        life: 0.4,
                        ..Mark::default()
                    });
                    p.lamp(at + Vec3::Y, VIOLET, 1.4, 5.0, 0.35);
                }
            }
            // Between two Mirrors nothing runs over the ground.
            if a.distance_squared(b) < 30.0 * 30.0 {
                fx.flows.push(Flow { to: b, ..Flow::new(Flowing::Trail, a, 1.7, 0.16) });
            }
        }
        Event::Cast { ability, unit, to, .. } => cast(fx, stage, bones, ability, unit, to),
        Event::Set { unit, on } => {
            if let Some((u, at)) = stage.seen(unit) {
                let Some(l) = fx.looks.of(u.kind) else { return };
                let p = &mut fx.pool;
                p.floor = stage.ground(at);
                dust(p, at.with_y(p.floor), l.wide * 1.2, 7.0 + 4.0 * l.wide, DUST);
                match l.people {
                    People::Rig => sparks(p, at + Vec3::Y * 0.4, Vec3::Y, GOLD, 9.0, 3.5),
                    People::Brine => crumbs(p, at + Vec3::Y * 0.1, 12.0, SAND, 3.0, 0.08),
                    People::Vit => {
                        shock(p, at, if on { 3.0 } else { 1.5 } * l.wide, l.ink());
                        glitter(p, at + Vec3::Y * l.tall * 0.5, l.wide, 10.0, l.ink());
                    }
                }
            }
        }
        // Words, sounds and the sea itself; `zones.rs` looks at the tide.
        Event::Alarm { .. }
        | Event::Learnt { .. }
        | Event::Refused { .. }
        | Event::Tide { .. }
        | Event::Ordered { .. }
        | Event::Out { .. }
        | Event::Over { .. } => {}
    }
}

/// The body of whoever stands exactly there.
fn body_at(stage: &Stage, looks: &Looks, at: Pos) -> Option<Vec3> {
    stage.game.sim.units.iter().find(|(_, u)| u.at == at && u.here()).map(|(_, u)| stage.chest(looks, u))
}
fn people(game: &Game, player: PlayerId) -> People {
    game.sim.player(player).people
}
/// Is he, or what carries him, to be seen? Then who it is.
pub fn shooter<'a>(stage: &Stage<'a>, id: UnitId) -> Option<&'a Unit> {
    let units = &stage.game.sim.units;
    let u = units.get(id)?;
    let outside = u.inside.map_or(Some(u), |car| units.get(car))?;
    stage.game.shows(outside).then_some(u)
}

/// The flash at a barrel or the sweep of a blade. `next`: one of the later barrels.
fn barrel(fx: &mut Effects, stage: &Stage, bones: &mut Bones, unit: UnitId, act: Act, shot: ShotKind, to: Vec3, next: bool) {
    let Some(u) = shooter(stage, unit) else { return };
    let Effects { pool: p, looks, later, .. } = fx;
    let Some(l) = looks.of(u.kind) else { return };
    let mut at = stage.muzzle(looks, bones, unit, act, Some(to));
    if l.key == "landship" && shot == ShotKind::Nail {
        // Its small guns sit in the paws.
        let paw = if p.rand.one() < 0.5 { "pawgun_l" } else { "pawgun_r" };
        at = bones.find(unit, paw).or(at);
    }
    let Some(at) = at.filter(|at| stage.shows(*at)) else { return };
    p.floor = stage.ground(at);
    if shot == ShotKind::Blow {
        let feet = stage.feet(u);
        let far = to - feet;
        let to = feet + far.clamp_length_max(l.wide + 2.6);
        hits::strikes(p, l, feet, at, to, next || act == Act::B);
    } else {
        let scale = (0.7 + l.tall * 0.18).clamp(0.8, 2.0);
        hits::leaves(p, shot, at, to, l.ink(), scale);
    }
    if !next && let Some(m) = l.muzzle(act) {
        let first = m.times.first().copied().unwrap_or(0.0);
        for t in m.times.iter().skip(1).take(4) {
            later.push(((t - first).max(0.03), Cue::Barrel { unit, act, shot, to }));
        }
    }
}

/// Shots without a way: lines of light, lightning, fire that is there at once, stings and spines.
fn at_once(fx: &mut Effects, stage: &Stage, bones: &mut Bones, unit: UnitId, act: Act, shot: ShotKind, to: Vec3) {
    // Whoever shoots out of the dark is not shown, but his light is, as far as the player can see.
    let Some(u) = stage.game.sim.units.get(unit) else { return };
    let Some(l) = fx.looks.of(u.kind) else { return };
    let from = stage.muzzle(&fx.looks, bones, unit, act, Some(to)).unwrap_or_else(|| stage.feet(u) + Vec3::Y);
    let (ink, scale) = (l.ink(), (0.7 + l.tall * 0.18).clamp(0.8, 2.0));
    let reach = l.wide + 1.4;
    match shot {
        ShotKind::Lightning | ShotKind::Beam | ShotKind::Ray => {
            if let Some((a, b)) = stage.clip(from, to) {
                fx.pool.floor = stage.ground(b);
                hits::line(&mut fx.pool, shot, a, b, ink, scale);
            }
        }
        _ if shooter(stage, unit).is_none() => {}
        ShotKind::Flame => {
            fx.flows.push(Flow { to, unit: Some(unit), kind: u.kind, ..Flow::new(Flowing::Cone, from, 1.0, 0.45) });
        }
        ShotKind::Fire => {
            fx.flows.push(Flow { to, unit: Some(unit), kind: u.kind, ..Flow::new(Flowing::Whirl, stage.feet(u), reach, 0.4) });
        }
        ShotKind::Sting | ShotKind::Spines | ShotKind::Nail | ShotKind::Shard => {
            // Too fast for a body of its own: a few streaks along its way.
            let far = from.distance(to).max(0.1);
            let way = (to - from) / far;
            let c = if shot == ShotKind::Nail { GOLD } else { ink };
            // One line for the eye, so that one sees who is meant.
            fx.pool.mark(Mark {
                sign: Sign::Trail { by: to.lerp(from, 0.4), to: to.lerp(from, 0.8) },
                at: to,
                size: 0.06,
                ink: hot(c, 1.8),
                life: 0.12,
                ..Mark::default()
            });
            fx.pool.burst(if shot == ShotKind::Spines { 9.0 } else { 3.0 }, |r| {
                let speed = 34.0 * r.within(0.8, 1.2);
                Bit {
                    form: Form::Streak,
                    at: from + r.dir() * 0.12,
                    go: (way + r.dir() * 0.04) * speed,
                    life: far / speed,
                    size: 0.06,
                    grow: 0.05,
                    ink: hot(c, 1.8),
                    end: c,
                    ..Bit::default()
                }
            });
        }
        _ => {}
    }
}

fn hit(
    fx: &mut Effects,
    stage: &Stage,
    way: Vec3,
    shot: ShotKind,
    at: Pos,
    high: bool,
    splash: i32,
    on: Option<UnitId>,
    damage: i32,
    shield: bool,
) {
    let struck = on.and_then(|id| stage.game.sim.units.get(id));
    let mut spot = struck.map_or_else(|| stage.goal(at, high), |u| stage.chest(&fx.looks, u));
    if !stage.shows(spot) {
        return;
    }
    let middle = spot;
    // What flew here is still known; else it came the way of the last shot.
    let near = |f: &&crate::shots::Flight| f.shot == shot && f.at.distance_squared(spot) < 9.0;
    let way = fx.flights.values().find(near).map_or(way, |f| f.go.normalize_or(way));
    let Effects { pool: p, looks, .. } = fx;
    p.floor = stage.ground(spot);
    let look = struck.and_then(|u| looks.of(u.kind));
    if let Some(l) = look {
        // On the skin, not in the middle.
        spot -= Vec3::new(way.x, way.y * 0.5, way.z) * l.wide * 0.8;
        // Someone hidden doesn't bleed for the enemy's eye.
        if struck.is_some_and(|u| stage.game.shows(u)) {
            if shield {
                hits::shield(p, l, middle);
            } else {
                hits::chips(p, l, spot, way, damage as f32 / 14.0);
            }
        }
    }
    // Those round about a burst get only what flies off them.
    let bursts = matches!(shot, ShotKind::Pile | ShotKind::Bomb | ShotKind::Pearl | ShotKind::Flak | ShotKind::Spines);
    if bursts && splash == 0 && on.is_some() {
        return;
    }
    let ink = if matches!(shot, ShotKind::Ray | ShotKind::Beam) { YELLOW } else { PORCELAIN };
    hits::lands(p, shot, spot, way, metres(splash), ink, stage.water(spot).is_some(), high);
}
