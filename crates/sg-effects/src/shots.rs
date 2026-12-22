//! Shots under way: a body for those that have one, taken from a stock and given back; the tail behind it; its way from the barrel to the goal.

use crate::{basics::*, hits, looks::*, pool::*, stage::*};
use bevy::{light::NotShadowCaster, prelude::*};
use sg_contract::{HZ, ShotId, ShotKind};
use sg_shape::{Ink, Shape, shade};
use sg_view::{AIR, Game, Mode, Paints, Rig, between, mesh, metres};

#[derive(Clone, Debug)]
pub struct Flight {
    pub shot: ShotKind,
    /// The barrel it left, and the place on the ground from which its way is counted.
    pub start: Vec3,
    pub first: Vec3,
    pub ink: Ink,
    pub at: Vec3,
    pub go: Vec3,
    pub age: f32,
    /// Large guns have large shots.
    pub scale: f32,
    pub entity: Option<Entity>,
}

/// Which of the paints a body wants.
#[derive(Clone, Copy, Debug)]
enum Coat {
    Solid,
    Metal,
    Glow,
}
/// Those that have a body; the others are light and drops only.
const BODIES: [ShotKind; 6] = [ShotKind::Harpoon, ShotKind::Pile, ShotKind::Bomb, ShotKind::Pearl, ShotKind::Sting, ShotKind::Shard];

/// The bodies of all shots, made once, and those of them that lie idle.
#[derive(Resource)]
pub struct Quiver {
    shapes: Vec<(ShotKind, Handle<Mesh>, Handle<StandardMaterial>)>,
    idle: Vec<(ShotKind, Entity)>,
}
#[derive(Component)]
pub struct Flying;

pub fn load(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, paints: Res<Paints>) {
    let shapes = BODIES.map(|shot| {
        let (shape, coat) = body(shot);
        let paint = match coat {
            Coat::Solid => &paints.solid,
            Coat::Metal => &paints.metal,
            Coat::Glow => &paints.glow,
        };
        (shot, meshes.add(mesh(shape)), paint.clone())
    });
    commands.insert_resource(Quiver { shapes: shapes.into(), idle: Vec::with_capacity(64) });
}

/// A body that flies along +z.
fn body(shot: ShotKind) -> (Shape, Coat) {
    let mut s = Shape::default();
    let v = Vec3::new;
    let coat = match shot {
        ShotKind::Harpoon => {
            s.taper(v(0.0, 0.0, -0.6), v(0.0, 0.0, 0.5), 0.035, 0.035, 5, hex(0x9AA7B5));
            s.taper(v(0.0, 0.0, 0.45), v(0.0, 0.0, 0.85), 0.1, 0.0, 4, hex(0xE4EAF0));
            for x in [-1.0f32, 1.0] {
                s.taper(v(0.0, 0.0, 0.5), v(x * 0.17, 0.0, 0.3), 0.04, 0.0, 4, hex(0xD9A441));
            }
            Coat::Metal
        }
        ShotKind::Pile => {
            // An iron pile with a hazard band and a glowing point.
            s.taper(v(0.0, 0.0, -0.75), v(0.0, 0.0, 0.5), 0.17, 0.17, 6, hex(0x3F4756));
            s.taper(v(0.0, 0.0, 0.5), v(0.0, 0.0, 0.95), 0.17, 0.0, 6, hex(0x9AA7B5));
            s.taper(v(0.0, 0.0, -0.25), v(0.0, 0.0, 0.0), 0.185, 0.185, 6, hex(0xF2C230));
            s.taper(v(0.0, 0.0, -0.9), v(0.0, 0.0, -0.72), 0.24, 0.24, 6, hex(0xF07A2A));
            Coat::Solid
        }
        ShotKind::Bomb => {
            // Scrap wired together: a drum, a wheel, a pot.
            s.taper(v(0.0, 0.0, -0.3), v(0.0, 0.0, 0.3), 0.26, 0.26, 7, hex(0x8A4A2A));
            s.taper(v(0.0, 0.0, -0.06), v(0.0, 0.0, 0.06), 0.29, 0.29, 7, hex(0xF2C230));
            s.taper(v(-0.26, 0.05, 0.05), v(-0.4, 0.05, 0.05), 0.2, 0.2, 7, hex(0x2B2F38));
            s.cuboid(v(0.22, 0.16, -0.1), v(0.12, 0.09, 0.2), Quat::from_rotation_y(0.5), hex(0x9AA7B5));
            Coat::Solid
        }
        ShotKind::Pearl => {
            // With the light of the evening on it, or it would be a flat white spot.
            s.ball(Vec3::ZERO, Vec3::splat(0.3), 10, hex(0xFFC4D2));
            Coat::Solid
        }
        ShotKind::Sting => {
            s.taper(v(0.0, 0.0, -0.35), v(0.0, 0.0, 0.1), 0.02, 0.07, 5, hex(0xFF7D6B));
            s.taper(v(0.0, 0.0, 0.1), v(0.0, 0.0, 0.5), 0.07, 0.0, 5, hex(0xF0D9AE));
            Coat::Solid
        }
        _ => {
            // A splinter of glass, sharp at both ends.
            s.taper(v(0.0, 0.0, -0.28), v(0.0, 0.0, 0.06), 0.0, 0.1, 4, shade(hex(0xBFE6FF), 0.5));
            s.taper(v(0.0, 0.0, 0.06), v(0.0, 0.0, 0.5), 0.1, 0.0, 4, shade(hex(0xFFF4D8), 0.6));
            Coat::Glow
        }
    };
    (s, coat)
}

/// How high it is thrown, for a throw of ten metres.
fn lob(shot: ShotKind) -> f32 {
    match shot {
        ShotKind::Pile => 2.3,
        ShotKind::Pearl => 2.6,
        ShotKind::Poison => 1.1,
        ShotKind::Bubble => 0.35,
        ShotKind::Fire => 0.8,
        _ => 0.0,
    }
}
/// The bright trail that tells who shoots at whom, also from high above: how long, half how wide, which colour.
fn trail(shot: ShotKind, own: Ink, chance: f32) -> (f32, f32, Ink) {
    match shot {
        ShotKind::Nail => (2.4, 0.055, hot(hex(0xFFB24A), 2.2)),
        ShotKind::Harpoon => (3.0, 0.05, thin(hot(hex(0xDDF0FF), 1.4), 0.8)),
        ShotKind::Pile => (5.0, 0.15, hot(hex(0xFF8A3A), 1.8)),
        ShotKind::Flak => (2.2, 0.08, hot(hex(0xFF8A3A), 1.8)),
        ShotKind::Bomb => (1.6, 0.12, thin(hot(hex(0xFF9A40), 1.4), 0.7)),
        ShotKind::Bubble => (2.4, 0.13, thin(hex(0x4FE8FF), 0.85)),
        ShotKind::Pearl => (6.0, 0.18, thin(hot(hex(0xFF8FB4), 1.2), 0.9)),
        ShotKind::Poison => (3.2, 0.15, thin(hex(0x8CFF2E), 0.9)),
        ShotKind::Sting | ShotKind::Spines => (2.2, 0.075, hot(hex(0xE05CFF), 1.3)),
        ShotKind::Shard => (2.8, 0.09, hot(SIX[(chance.abs() * 7.0) as usize % 6], 1.6)),
        ShotKind::Fire | ShotKind::Flame => (2.0, 0.18, FIRE),
        ShotKind::Lightning | ShotKind::Ray | ShotKind::Beam | ShotKind::Blow => (3.0, 0.11, hot(own, 1.8)),
    }
}
/// Turns a second, over its own front.
fn tumble(shot: ShotKind) -> f32 {
    match shot {
        ShotKind::Bomb => 5.0,
        ShotKind::Pearl => 3.0,
        _ => 0.0,
    }
}
fn height(f: &Flight, end: f32, u: f32, far: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    // Bombs fall more and more steeply.
    let line = if f.shot == ShotKind::Bomb { u * u } else { u };
    f.start.y + (end - f.start.y) * line + lob(f.shot) * (far / 10.0).clamp(0.15, 2.0) * 4.0 * u * (1.0 - u)
}

/// Takes note of a new shot. It starts at the barrel of the one who sent it.
fn leaves(fx: &mut Effects, stage: &Stage, bones: &mut Bones, id: ShotId) {
    let Some(s) = stage.game.sim.shots.get(id) else { return };
    let first = stage.floor(s.from);
    let to = stage.goal(s.to, s.high);
    let hand = stage.muzzle(&fx.looks, bones, s.from_unit, stage.act(s.from_unit), Some(to));
    let age = stage.game.sim.units.get(s.from_unit).map_or(0, |u| u.age);
    let look = fx.looks.aged(s.kind, age);
    let lift = if look.is_some_and(|l| l.flies) { AIR } else { 0.0 };
    // It has moved on when the shot is only seen later, after a load.
    let start = hand.filter(|h| Vec2::new(h.x - first.x, h.z - first.z).length() < 6.0).unwrap_or(first + Vec3::Y * (lift + 1.0));
    let scale = look.map_or(1.0, |l| (0.75 + l.tall / l.grown * 0.12).clamp(0.8, 1.5) * l.grown);
    let ink = look.map_or([1.0, 0.8, 0.5, 1.0], |l| l.ink());
    fx.flights.insert(id, Flight { shot: s.shot, start, first, ink, at: start, go: to - start, age: 0.0, scale, entity: None });
}

pub fn fly(
    mut commands: Commands,
    game: Res<Game>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    mut quiver: ResMut<Quiver>,
    mut bones: Bones,
    mut fx: ResMut<Effects>,
    mut bodies: Query<(&mut Transform, &mut Visibility), With<Flying>>,
) {
    if *mode == Mode::Title {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let fx = &mut *fx;
    for (id, _) in game.sim.shots.iter() {
        if !fx.flights.contains_key(&id) {
            leaves(fx, &stage, &mut bones, id);
        }
    }
    let Effects { pool: p, flights, looks, .. } = fx;
    let dt = p.dt;
    let looks = &*looks;
    let Quiver { shapes, idle } = &mut *quiver;
    flights.retain(|id, f| {
        let Some(s) = game.sim.shots.get(*id) else {
            if let Some(e) = f.entity {
                if let Ok((_, mut seen)) = bodies.get_mut(e) {
                    *seen = Visibility::Hidden;
                }
                idle.push((f.shot, e));
            }
            return false;
        };
        f.age += dt;
        let ground = between(s.was, s.at, game.part);
        let end = s.target.and_then(|t| game.sim.units.get(t)).map_or_else(|| stage.goal(s.to, s.high), |u| stage.chest(looks, u));
        let far = Vec2::new(end.x - f.first.x, end.z - f.first.z).length().max(0.1);
        let gone = Vec2::new(ground.x - f.first.x, ground.z - f.first.z).length();
        let u = (gone / far).clamp(0.0, 1.0);
        // Out of the barrel it joins the straight way over the ground.
        let side = Vec3::new(f.start.x - f.first.x, 0.0, f.start.z - f.first.z) * (1.0 - u);
        let at = Vec3::new(ground.x, height(f, end.y, u, far), ground.z) + side;
        let way = Vec3::new(end.x - f.first.x, 0.0, end.z - f.first.z).normalize_or(Vec3::Z);
        let next = way * 0.4 + Vec3::Y * (height(f, end.y, u + 0.4 / far, far) - height(f, end.y, u, far));
        let speed = metres(s.speed) * HZ as f32;
        f.go = next.normalize_or(Vec3::Z) * speed;
        f.at = at;
        let shown = stage.shows(at);
        if shown {
            p.floor = stage.ground(at);
            let (long, size, ink) = trail(f.shot, f.ink, f.start.x);
            let long = long.min(far * u);
            if long > 0.15 {
                // The way it came, bow and all.
                let hand = Vec3::new(f.start.x - f.first.x, 0.0, f.start.z - f.first.z);
                let back = |metres: f32| {
                    let v = (u - metres / far).max(0.0);
                    let high = height(f, end.y, v, far) - height(f, end.y, u, far);
                    at - way * (u - v) * far + Vec3::Y * high + hand * (u - v)
                };
                let sign = Sign::Trail { by: back(long * 0.5), to: back(long) };
                p.mark(Mark { sign, at, size: size * f.scale, ink, life: 0.0, ..Mark::default() });
            }
            tail(p, f, far * u);
        }
        let Some((_, shape, paint)) = shapes.iter().find(|b| b.0 == f.shot) else { return true };
        let steep = (f.go.y / speed.max(0.1)).clamp(-1.0, 1.0).asin();
        let turn = Quat::from_rotation_y(turn_of(way)) * Quat::from_rotation_x(f.age * tumble(f.shot) - steep);
        let turn = if f.shot == ShotKind::Shard { turn * Quat::from_rotation_z(f.age * 14.0) } else { turn };
        let pose = Transform { translation: at, rotation: turn, scale: Vec3::splat(f.scale) };
        let seen = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if f.entity.is_none() {
            f.entity = idle.iter().position(|(shot, _)| *shot == f.shot).map(|nr| idle.swap_remove(nr).1);
        }
        match f.entity {
            Some(e) => {
                if let Ok((mut place, mut visible)) = bodies.get_mut(e) {
                    *place = pose;
                    visible.set_if_neq(seen);
                }
            }
            None => {
                let e = commands.spawn((Mesh3d(shape.clone()), MeshMaterial3d(paint.clone()), pose, seen, Flying, NotShadowCaster));
                f.entity = Some(e.id());
            }
        }
        true
    });
}

/// Another game: everybody back into the quiver.
pub fn rest(fx: &mut Effects, quiver: &mut Quiver, bodies: &mut Query<&mut Visibility, With<Flying>>) {
    for (_, f) in fx.flights.drain() {
        if let Some(e) = f.entity {
            if let Ok(mut seen) = bodies.get_mut(e) {
                *seen = Visibility::Hidden;
            }
            quiver.idle.push((f.shot, e));
        }
    }
}

/// One frame of a flight. `gone`: metres since it left.
fn tail(p: &mut Pool, f: &Flight, gone: f32) {
    let (c, at, go, k) = (f.ink, f.at, f.go, f.scale);
    let back = -go.normalize_or_zero();
    let now = p.now;
    // Drawn anew each frame at the place where it is.
    let mut dot = |form: Form, size: f32, ink: Ink, add: bool, turn: f32| {
        p.put(Bit { form, at, go, life: 0.0, size: size * k, grow: size * k, ink, end: ink, add, turn, ..Bit::default() });
    };
    match f.shot {
        ShotKind::Nail => {
            dot(Form::Streak, 0.085, hot(hex(0xFFD27A), 3.0), true, 0.0);
            dot(Form::Soft, 0.2, thin(hot(hex(0xFF9A40), 1.2), 0.5), true, 0.0);
        }
        ShotKind::Harpoon => {
            // The line runs after it for a while, then it is let go.
            let long = gone.min(9.0);
            let tight = back * long;
            let sag = 0.1 + long * 0.03;
            p.mark(Mark {
                sign: Sign::Rope { to: at + tight, sag },
                at,
                size: 0.035,
                ink: [0.6, 0.5, 0.33, 0.9],
                life: 0.0,
                add: false,
                ..Mark::default()
            });
            p.rate(30.0, |r| streak(r, at, back, [0.9, 0.95, 1.0, 0.5], 0.03));
        }
        ShotKind::Pile => {
            dot(Form::Soft, 0.5, thin(hot(hex(0xFF8A3A), 1.2), 0.4), true, 0.0);
            p.rate(40.0, |r| puff(r, at + back * 0.7, 0.16, thin([0.3, 0.26, 0.24, 1.0], 0.4), 0.9));
        }
        ShotKind::Flak => {
            dot(Form::Chunk, 0.13, [0.12, 0.1, 0.09, 1.0], false, now * 9.0);
            dot(Form::Soft, 0.3, thin(hot(hex(0xFF8A3A), 1.6), 0.6), true, 0.0);
            p.rate(45.0, |r| puff(r, at, 0.1, thin([0.5, 0.46, 0.44, 1.0], 0.4), 0.6));
        }
        ShotKind::Bomb => {
            p.rate(16.0, |r| puff(r, at, 0.14, thin(SMOKE, 0.4), 0.6));
            p.rate(12.0, |r| streak(r, at, back, hot(GOLD, 2.0), 0.03));
        }
        ShotKind::Bubble => {
            let beat = 1.0 + 0.1 * (now * 21.0 + f.start.x).sin();
            dot(Form::Bubble, 0.32 * beat, thin([0.4, 0.95, 1.0, 1.0], 0.95), false, 0.0);
            dot(Form::Soft, 0.3, thin(hot(hex(0x7DFFF0), 0.7), 0.5), true, 0.0);
            p.rate(24.0, |r| {
                let size = r.within(0.04, 0.09);
                Bit {
                    form: Form::Bubble,
                    at: at + back * 0.2 + r.dir() * 0.15,
                    go: go * 0.1 + r.dir() * 0.4,
                    pull: -0.5,
                    life: r.within(0.25, 0.6),
                    size,
                    grow: size * 1.2,
                    ink: [0.6, 1.0, 0.97, 0.8],
                    end: [0.6, 1.0, 0.97, 0.4],
                    add: false,
                    ..Bit::default()
                }
            });
        }
        ShotKind::Pearl => {
            dot(Form::Soft, 0.7, thin(hex(0xFF9DBB), 0.45), true, 0.0);
            p.rate(36.0, |r| wet(r, at, go, [0.75, 0.9, 1.0, 0.7], 0.06));
        }
        ShotKind::Poison => {
            let c = hex(0x9DFF3C);
            dot(Form::Drop, 0.24, thin(shade(c, 0.8), 1.0), false, 0.0);
            dot(Form::Soft, 0.4, thin(hot(c, 0.8), 0.4), true, 0.0);
            p.rate(28.0, |r| wet(r, at, go, thin(shade(c, 0.8), 0.9), 0.07));
        }
        ShotKind::Sting | ShotKind::Spines => {
            if f.shot == ShotKind::Spines {
                dot(Form::Streak, 0.09, [0.9, 0.75, 0.5, 1.0], false, 0.0);
            }
            p.rate(26.0, |r| wet(r, at, go, [0.9, 0.35, 0.8, 0.8], 0.045));
        }
        ShotKind::Shard => {
            let c = SIX[(f.start.x.abs() * 7.0) as usize % 6];
            dot(Form::Soft, 0.4, thin(hot(c, 1.6), 0.6), true, 0.0);
            p.rate(34.0, |r| streak(r, at, back, hot(c, 1.8), 0.045));
        }
        ShotKind::Fire | ShotKind::Flame => {
            dot(Form::Flame, 0.35, FIRE, true, now * 4.0);
            flames(p, at, go * 0.1, 0.1, 40.0 * p.dt, 0.25);
        }
        ShotKind::Lightning | ShotKind::Ray | ShotKind::Beam | ShotKind::Blow => {
            dot(Form::Star, 0.6, hot(c, 2.2), true, now * 6.0);
            dot(Form::Soft, 0.4, hot(c, 1.6), true, 0.0);
            p.rate(40.0, |r| streak(r, at, back, hot(c, 1.8), 0.05));
        }
    }
    if matches!(f.shot, ShotKind::Pile | ShotKind::Pearl | ShotKind::Bomb) {
        // A shadow that shows where it comes down.
        let floor = Vec3::new(at.x, p.floor, at.z);
        p.mark(Mark { at: floor, size: 0.6 * k, ink: [0.0, 0.0, 0.02, 0.4], life: 0.0, add: false, ..Mark::default() });
        hits::lamp_of(p, f.shot, at);
    }
}
fn streak(r: &mut Rand, at: Vec3, back: Vec3, ink: Ink, size: f32) -> Bit {
    let from = at + back * r.one() * 0.4 + r.dir() * size;
    Bit {
        form: Form::Streak,
        at: from,
        go: back * 1.5 + r.dir() * 0.4,
        life: r.within(0.12, 0.3),
        size,
        grow: 0.01,
        ink,
        end: clear(ink),
        ..Bit::default()
    }
}
fn puff(r: &mut Rand, at: Vec3, size: f32, ink: Ink, life: f32) -> Bit {
    Bit {
        at: at + r.dir() * size * 0.5,
        go: r.dir() * 0.3,
        life: life * r.within(0.6, 1.2),
        size,
        grow: size * 3.0,
        ink,
        end: clear(ink),
        add: false,
        spin: r.both(),
        ..Bit::default()
    }
}
fn wet(r: &mut Rand, at: Vec3, go: Vec3, ink: Ink, size: f32) -> Bit {
    Bit {
        form: Form::Drop,
        at: at + r.dir() * size * 1.5,
        go: go * 0.2 + r.dir() * 0.5,
        pull: 7.0,
        life: r.within(0.2, 0.45),
        size,
        grow: 0.015,
        ink,
        end: thin(ink, 0.2),
        add: false,
        ..Bit::default()
    }
}
