//! Where each figure is, which way it looks, how large it is, what it does and what it looks like, from the state of the simulation.

use crate::{
    actor::{Actor, Holder, passed, sized},
    clips::{Pace, Want, built, choose},
    coats::Coat,
    models::Models,
    stage::{Figure, Lens, Who},
};
use bevy::prelude::*;
use sg_view::{
    AIR, Chosen, Eye, Game, Mode, Options, TILE,
    c::{Affliction, Clip, Go, HZ, Pos, Unit, Wreck, middle_of},
    height, place, pos_at, spot,
};
use std::f32::consts::{PI, TAU};

/// Young, Grown, Elder.
const AGES: [f32; 3] = [1.0, 1.18, 1.4];
/// Seconds after which a model nobody sees goes back into the pool.
const AWAY: f32 = 2.5;
/// Seconds a fallen one lies there, and in which it then sinks.
const LIES: f32 = 3.0;
const SINKS: f32 = 1.4;
/// Seconds of a fall out of the air.
const DROPS: f32 = 0.9;
/// So much salt fills the back of a Mule.
const LOAD: f32 = 8.0;

pub fn follow(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    models: Res<Models>,
    options: Res<Options>,
    chosen: Res<Chosen>,
    mut frame: Local<u32>,
    mut crowd: Local<usize>,
    eye: Single<(&Transform, &Projection), (With<Eye>, Without<Figure>, Without<Holder>)>,
    mut figures: Query<(&mut Figure, &mut Actor, &mut Transform, &mut Visibility)>,
    mut holders: Query<&mut Transform, (With<Holder>, Without<Figure>)>,
) {
    let (real, dt) = (time.delta_secs().min(0.1), passed(&time, *mode, &game));
    let now = game.sim.tick as f32 + game.part;
    let lens = Lens::new(eye.0, eye.1);
    *frame = frame.wrapping_add(1);
    // With very many on the screen every other frame is enough for each.
    let halved = *crowd > [90, 180, 320][usize::from(options.quality.min(2))];
    let mut busy = 0;

    for (mut figure, mut actor, mut at, mut visible) in &mut figures {
        let f = &mut *figure;
        let Some(who) = f.who else { continue };
        let Some(model) = models.get(actor.kind) else { continue };
        actor.player = f.player.0;
        let known = match who {
            Who::Unit(id) => game.sim.units.get(id).map(|u| unit(&game, u, f, &mut actor, model, now, dt)),
            Who::Wreck(id) => game.sim.wrecks.get(id).map(|w| wreck(&game, w, f, &mut actor, now, dt)),
            Who::Memory(id) => {
                let list = game.sim.known.get(usize::from(game.me.0)).map(|k| &k.remembered);
                list.and_then(|l| l.iter().find(|r| r.unit == id)).map(|r| {
                    f.at = place(r.at) + Vec3::Y * height(&game.sim.map, r.at);
                    (f.ground, f.yaw, f.size, f.shown, f.lit) = (f.at.y, 0.0, 1.0, true, false);
                    (actor.want, actor.coat, actor.swivel) = (Want::at(Clip::Idle, 0, 0.0), Coat::Grey, 0.0);
                })
            }
            Who::Plan => chosen.ghost.map(|(kind, tile, _)| {
                let size = game.rules.kinds.get(usize::from(kind.0)).and_then(|k| k.size).unwrap_or((1, 1));
                let middle = middle_of(tile, size);
                f.at = place(middle) + Vec3::Y * height(&game.sim.map, tile.middle());
                (f.ground, f.yaw, f.size, f.shown, f.lit) = (f.at.y, 0.0, 1.0, true, false);
                (actor.want, actor.coat, actor.swivel) = (Want::at(Clip::Idle, 0, 0.0), Coat::Faint, 0.0);
            }),
            Who::Fallen(_) => {
                fallen(f, &mut actor, dt);
                Some(())
            }
        };
        if known.is_none() {
            // Gone since the last look: `census` clears up.
            continue;
        }

        // ---- Whether anybody sees it
        let tall = f.tall * f.size;
        let (middle, reach) = (f.at + Vec3::Y * tall * 0.5, (f.wide * f.size).max(tall * 0.6));
        let in_view = lens.sees(middle, reach + 0.5);
        // A little further out than where `census` brings them in.
        f.away = if f.shown && lens.sees(middle, reach + 3.5) { 0.0 } else { f.away + real };
        if f.away > AWAY {
            f.over = true;
        }
        let wish = if f.shown { Visibility::Inherited } else { Visibility::Hidden };
        if *visible != wish {
            *visible = wish;
        }
        let turn = !halved || (*frame).wrapping_add(actor.seed).is_multiple_of(2);
        let looks = f.shown && in_view;
        actor.awake = f.fresh || (looks && turn);
        busy += usize::from(looks);

        // ---- Put it there
        *at = Transform { translation: f.at, rotation: Quat::from_rotation_y(f.yaw), scale: Vec3::ONE };
        if f.shown
            && let Ok(mut holder) = holders.get_mut(actor.holder)
        {
            let mut scale = Vec3::new(f.size * f.swell, f.size * (2.0 - f.swell), f.size * f.swell);
            if f.plain {
                scale *= Vec3::new(f.wide * 2.0, f.tall, f.wide * 2.0);
            }
            let turn = Quat::from_rotation_z(f.lean.x) * Quat::from_rotation_x(f.lean.y);
            let new = Transform { translation: Vec3::Y * f.hop, rotation: turn, scale };
            // Most stand upright all the time: unchanged ones cost nothing further on.
            if *holder != new {
                *holder = new;
            }
        }
        f.fresh = false;
    }
    *crowd = busy;
}

fn yaw(look: Pos) -> f32 {
    if look == Pos::default() { 0.0 } else { (look.x as f32).atan2(look.y as f32) }
}
/// The short way round.
fn off(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}
/// The part of a way that is gone in `dt` seconds.
pub fn toward(quick: f32, dt: f32) -> f32 {
    1.0 - (-quick * dt).exp()
}

fn unit(game: &Game, u: &Unit, f: &mut Figure, actor: &mut Actor, model: &crate::models::Model, now: f32, dt: f32) {
    let sim = &game.sim;
    let Some(kind) = game.rules.kinds.get(usize::from(u.kind.0)) else { return };
    f.player = u.player;
    f.shown = game.shows(u);
    f.lit = f.building && u.finished() && !u.rig.packed;

    // ---- Where. A step through a mirror is not a walk.
    let step = place(u.was).distance(place(u.at));
    let leaps = step > TILE * 1.6;
    f.at = spot(&sim.map, &game.rules, u, if leaps { 1.0 } else { game.part });
    if f.aside != Vec2::ZERO {
        // See `crowd`.
        let there = f.at + Vec3::new(f.aside.x, 0.0, f.aside.y);
        let floor = height(&sim.map, pos_at(there));
        f.at = if f.flies || (floor - there.y).abs() > 0.8 { there } else { there.with_y(floor) };
    }
    f.ground = if f.flies { f.at.y - AIR } else { f.at.y };
    let pace = if leaps { 0.0 } else { step * HZ as f32 };
    f.pace += (pace - f.pace) * if f.fresh { 1.0 } else { toward(14.0, dt) };
    let beat = now * 0.09 + (actor.seed % 7) as f32;
    let hop = match u.go {
        // Not all at the same height: two that cross don't go through each other.
        _ if f.flies => 0.14 * beat.sin() + ((actor.seed % 5) as f32 - 2.0) * 0.32,
        _ if u.vit.melt.is_some() => 0.45,
        // A leap is high in the middle; whoever is dragged stays on the ground.
        Go::Flung(..) if u.brine.leaping.is_some() => 1.7,
        _ => 0.0,
    };
    f.hop += (hop - f.hop) * if f.fresh { 1.0 } else { toward(9.0, dt) };

    // ---- How large
    let size = if kind.people == sg_view::c::People::Brine && !f.building { AGES[usize::from(u.age.min(2))] } else { 1.0 };
    let size = size * model.scale;
    f.size += (size - f.size) * if f.fresh { 1.0 } else { toward(2.5, dt) };

    f.swell = if u.brine.moult.is_some() {
        1.0 + 0.07 * (now * 0.55).sin()
    } else if u.vit.melt.is_some() {
        0.94 + 0.05 * (now * 1.3).sin()
    } else {
        1.0
    };

    // ---- Which way. Buildings stand square, wherever they came from.
    let stands = f.building && !u.rig.packed;
    let to = if stands { 0.0 } else { yaw(u.face) };
    let turn = off(f.yaw, to);
    let stunned = u.has(Affliction::Stunned, sim.tick);
    if f.fresh || leaps {
        f.yaw = to;
    } else if !stunned || stands {
        // The large ones turn slowly.
        f.yaw += turn * toward(if stands { 2.5 } else { (12.0 / f.wide.max(0.6)).clamp(4.0, 13.0) }, dt);
    }
    f.yaw = off(0.0, f.yaw);
    let bank = if f.flies { 0.55 } else { 0.08 };
    let side = -turn.clamp(-1.0, 1.0) * bank * (f.pace * 0.4).min(1.0);
    let ahead = if f.flies { (f.pace * 0.025).min(0.16) } else { 0.0 };
    let quick = toward(7.0, dt);
    f.lean.x += (if stands { 0.0 } else { side } - f.lean.x) * quick;
    f.lean.y += (ahead - f.lean.y) * quick;
    if f.lean.abs().max_element() < 0.002 {
        f.lean = Vec2::ZERO;
    }

    // ---- What it does
    let part = built(u, kind, now);
    let own = 0.93 + (actor.seed % 15) as f32 * 0.01;
    let gait = sized(&model.gait, f.size);
    let want = choose(u, kind, now, f.pace, &gait, part, own);
    if stunned && !f.fresh {
        // Stays in the middle of what it was doing.
        actor.want.pace = Pace::Loop(0.0);
    } else {
        actor.want = want;
    }
    let aim = if part.is_some() || u.rig.packed || u.aim == Pos::default() { 0.0 } else { off(f.yaw, yaw(u.aim)) };
    if !stunned {
        let turn = off(actor.swivel, aim);
        actor.swivel = off(0.0, actor.swivel + turn * if f.fresh { 1.0 } else { toward(9.0, dt) });
    }
    actor.burden = u.harvest.load as f32 / LOAD;

    // ---- What it looks like. A false image is one only for those who made it.
    let friend = game.all_seeing || sim.players.get(usize::from(u.player.0)).is_some_and(|p| p.team == game.mine().team);
    actor.coat = match () {
        _ if u.vit.melt.is_some() => Coat::Hot,
        _ if u.image_until.is_some() && friend => Coat::Image,
        _ if u.hidden => Coat::Faint,
        _ => Coat::Own(if f.building { 0 } else { u.age.min(2) }),
    };
}

fn wreck(game: &Game, w: &Wreck, f: &mut Figure, actor: &mut Actor, now: f32, dt: f32) {
    let seconds = ((now - w.since as f32) / HZ as f32).max(0.0);
    let known = game.known(w.at.tile());
    // It was there when it was last seen.
    f.shown = known == 2 || (f.shown && known == 1);
    f.lit = false;
    let floor = height(&game.sim.map, w.at);
    f.ground = floor;
    f.at = place(w.at) + Vec3::Y * (floor + drop(f.flies, seconds));
    if f.fresh {
        f.yaw = if f.building { 0.0 } else { yaw(w.face) };
    }
    (f.pace, f.swell) = (0.0, 1.0);
    f.hop *= 1.0 - toward(9.0, dt);
    // Somebody is starting it again: it coughs.
    f.lean = if w.by.is_some() && w.started > 0 { Vec2::new((now * 1.9).sin() * 0.03, (now * 2.7).sin() * 0.02) } else { Vec2::ZERO };
    actor.want = Want::at(Clip::Death, 0, seconds);
    actor.coat = if seconds > 1.3 { Coat::Burnt } else { Coat::Own(0) };
}

/// The last clip, then down into the ground.
fn fallen(f: &mut Figure, actor: &mut Actor, dt: f32) {
    let before = f.fallen;
    f.swell = 1.0;
    f.fallen += dt;
    f.lit = false;
    f.lean *= 1.0 - toward(5.0, dt);
    if f.flies {
        f.at.y = f.ground + drop(true, f.fallen);
    }
    let sunk = |t: f32| ((t - LIES) / SINKS).clamp(0.0, 1.0).powi(2) * (f.tall * f.size * 0.5 + 0.4);
    f.at.y -= if f.flies { sunk(f.fallen) } else { sunk(f.fallen) - sunk(before) };
    if matches!(actor.coat, Coat::Faint | Coat::Hot) {
        actor.coat = Coat::Own(0);
    }
    actor.want = Want::at(Clip::Death, 0, f.fallen);
    if f.fallen > LIES + SINKS {
        f.over = true;
    }
}
/// How high a flyer still is, so many seconds after it was hit for the last time.
fn drop(flies: bool, seconds: f32) -> f32 {
    if flies { AIR * (1.0 - (seconds / DROPS).min(1.0).powi(2)) } else { 0.0 }
}
