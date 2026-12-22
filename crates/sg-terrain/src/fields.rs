//! Salt that grows out of the sand and shrinks as it is carried away, and vents with their plume of Glow. What the player does not see
//! now stays as he knew it.

use crate::{
    fog::Fog,
    look::{blend, hash, smooth},
    paint::Stuff,
};
use bevy::{light::NotShadowCaster, platform::collections::HashMap, prelude::*};
use sg_contract::{Field, FieldId, Good};
use sg_shape::{Ink, Shape, alpha, ink, shade};
use sg_view::{Eye, Game, Glow, Options, Paints};
use std::f32::consts::TAU;

/// The colour of Glow, as light and as gas.
pub const GLOW: u32 = 0xB8FF5E;
/// Shapes of salt, and how many sizes of each: whole, half gone, a rest.
const SHAPES: u32 = 4;
const SIZES: usize = 3;
/// Puffs of a vent, and seconds each lives.
const PUFFS: u32 = 8;
const LIFE: f32 = 5.0;

#[derive(Resource)]
pub struct Forms {
    salt: Vec<[Handle<Mesh>; SIZES]>,
    vent: Handle<Mesh>,
    cracks: Handle<Mesh>,
    puff: Handle<Mesh>,
}

struct Shown {
    good: Good,
    /// Middle of its tiles in the net of the fog.
    at: Vec3,
    body: Entity,
    /// Of a vent: its light, its puffs.
    cracks: Option<Entity>,
    puffs: Vec<Entity>,
    /// 0 to 1: what is left, as drawn and as last seen.
    left: f32,
    goal: f32,
    used: bool,
    size: usize,
    sight: u8,
}
#[derive(Resource, Default)]
pub struct Fields {
    round: Option<u32>,
    rows: HashMap<FieldId, Shown>,
}

/// A puff of gas over a vent.
#[derive(Component)]
pub struct Puff {
    home: Vec3,
    nr: u32,
    on: bool,
}

pub fn forge(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let salt = (0..SHAPES).map(|nr| std::array::from_fn(|size| meshes.add(sg_view::mesh(crystals(nr, size))))).collect();
    let (rock, cracks) = vent();
    let mut puff = Shape::default();
    let c = blend(ink(GLOW), ink(0xFFFFFF), 0.25);
    puff.plate(Vec3::ZERO, 1.0, 12, alpha(c, 0.34), alpha(c, 0.0));
    // It stands upright and is turned to the camera.
    let stand = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let mut upright = Shape::default();
    upright.add(&puff, Vec3::ZERO, stand, 1.0);
    commands.insert_resource(Forms {
        salt,
        vent: meshes.add(sg_view::mesh(rock)),
        cracks: meshes.add(sg_view::mesh(cracks)),
        puff: meshes.add(sg_view::mesh(upright)),
    });
}

/// A six-sided crystal with a point, white at the tip.
fn crystal(s: &mut Shape, foot: Vec3, way: Vec3, high: f32, r: f32, c: Ink) {
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)) * Quat::from_rotation_y(high * 37.0);
    let (low, tip) = (shade(c, 0.72), blend(c, ink(0xFFFFFF), 0.72));
    let at = |i: u32, r: f32, y: f32| {
        let a = (i % 6) as f32 / 6.0 * TAU;
        foot + turn * Vec3::new(a.sin() * r, y, a.cos() * r)
    };
    // The point sits a little to one side, as real ones do.
    let top = foot + turn * Vec3::new(r * 0.25, high, r * 0.1);
    for i in 0..6 {
        let (neck, light) = (high * 0.74, 0.86 + 0.05 * (i % 4) as f32);
        s.quad_of(
            [at(i, r * 0.86, -0.1), at(i + 1, r * 0.86, -0.1), at(i + 1, r, neck), at(i, r, neck)],
            [low, low, shade(blend(c, tip, 0.45), light), shade(blend(c, tip, 0.45), light)],
        );
        s.tri([at(i, r, neck), at(i + 1, r, neck), top], shade(tip, 0.88 + 0.06 * (i % 3) as f32));
    }
}
/// A group of them on a crust; `size` 0 is whole.
fn crystals(nr: u32, size: usize) -> Shape {
    let mut s = Shape::default();
    let r = |k: i32| hash(nr as i32 * 31 + 5, k, 91);
    let mound = [0.86, 0.80, 0.66][size.min(2)];
    s.lathe(
        Vec3::ZERO,
        &[(mound, -0.12), (mound * 0.92, 0.07), (mound * 0.5, 0.17), (0.0, 0.2)],
        9,
        &[ink(0xD9B7A8), ink(0xF2DDD6), ink(0xFBF1EE)],
    );
    s.bend(|p| p * Vec3::new(0.9 + 0.2 * hash((p.x * 9.0) as i32, nr as i32, (p.z * 9.0) as i32), 1.0, 1.0));
    let (count, tall) = [(8, 1.0), (5, 0.72), (3, 0.42)][size.min(2)];
    for k in 0..count {
        // The tallest in the middle, the others lean away from it.
        let a = (k as f32 + 0.6 * r(k * 5)) * TAU / (count - 1).max(1) as f32;
        let far = if k == 0 { 0.0 } else { 0.30 + 0.26 * r(k * 5 + 1) };
        let out = Vec3::new(a.sin(), 0.0, a.cos());
        let high = if k == 0 { 1.75 } else { 0.62 + 0.72 * r(k * 5 + 2) } * tall;
        let thick = if k == 0 { 0.27 } else { 0.13 + 0.11 * r(k * 5 + 3) } * (0.6 + 0.4 * tall);
        let c = blend(ink(0xF09CB4), ink(0xF7D3D2), r(k * 5 + 4));
        crystal(&mut s, out * far, Vec3::Y + out * (0.12 + far * 1.1), high, thick, c);
    }
    s
}
/// Dark chimneys round a hole; and what shines in it.
fn vent() -> (Shape, Shape) {
    let (mut rock, mut light) = (Shape::default(), Shape::default());
    let stone = [ink(0x4A4552), ink(0x6A6270), ink(0x8A7F86), ink(0xC6D07A)];
    rock.lathe(Vec3::ZERO, &[(1.75, -0.15), (1.45, 0.08), (0.95, 0.30), (0.62, 0.62), (0.42, 0.58), (0.36, 0.20)], 11, &stone);
    for k in 0..5 {
        let r = |n: i32| hash(k, n, 92);
        let a = (k as f32 + 0.5 * r(0)) * TAU / 5.0;
        let (at, big) = (Vec3::new(a.sin(), 0.0, a.cos()) * (1.0 + 0.3 * r(1)), 0.5 + 0.5 * r(2));
        rock.lathe(at, &[(0.42 * big, -0.1), (0.30 * big, 0.35 * big), (0.20 * big, 0.80 * big), (0.12 * big, 0.76 * big)], 7, &stone);
        light.plate(at + Vec3::Y * 0.765 * big, 0.125 * big, 6, ink(0xE6FFB0), ink(GLOW));
    }
    rock.bend(|p| {
        p + Vec3::new(hash((p.z * 20.0) as i32, 1, (p.y * 20.0) as i32) - 0.5, 0.0, hash((p.x * 20.0) as i32, 2, (p.y * 20.0) as i32) - 0.5)
            * 0.14
    });
    rock.grain(7, 0.1);
    light.plate(Vec3::Y * 0.42, 0.42, 9, ink(0xF2FFD0), ink(GLOW));
    // Cracks in the ground.
    for k in 0..7 {
        let r = |n: i32| hash(k, n, 93);
        let a = (k as f32 + 0.6 * r(0)) * TAU / 7.0;
        let (way, side) = (Vec3::new(a.sin(), 0.0, a.cos()), Vec3::new(a.cos(), 0.0, -a.sin()));
        let (from, to) = (way * 1.42 + Vec3::Y * 0.13, way * (1.7 + 0.35 * r(1)) + side * (r(2) - 0.5) * 0.5 + Vec3::Y * 0.05);
        light.tri_out([from - side * 0.06, from + side * 0.06, to], Vec3::Y, shade(ink(GLOW), 0.7));
    }
    (rock, light)
}

pub fn tend(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    fog: Res<Fog>,
    stuff: Res<Stuff>,
    paints: Res<Paints>,
    forms: Res<Forms>,
    mut fields: ResMut<Fields>,
    mut bodies: Query<&mut Transform>,
    mut puffs: Query<&mut Puff>,
) {
    let fields = &mut *fields;
    if fields.round != Some(game.round) {
        for (_, s) in fields.rows.drain() {
            clear(&mut commands, &s);
        }
        fields.round = Some(game.round);
    }
    // A vent counts as seen when any part of it is.
    let sight = |at: Vec3| match fog.at(at.x, at.z) {
        v if v > 1.3 => 2,
        v if v > 0.45 => 1,
        _ => 0,
    };
    for (id, field) in game.sim.fields.iter() {
        let share = (field.left as f32 / field.full.max(1) as f32).clamp(0.0, 1.0);
        let Some(s) = fields.rows.get_mut(&id) else {
            let at = sg_view::place(field.middle());
            if sight(at) > 0 {
                fields.rows.insert(id, raise(&mut commands, &game, &stuff, &paints, &forms, id, field, share));
            }
            continue;
        };
        if sight(s.at) == 2 {
            (s.goal, s.used) = (share, field.used_by.is_some());
        }
    }
    let step = time.delta_secs() * 0.5;
    let mut gone = Vec::new();
    for (id, s) in &mut fields.rows {
        let now = sight(s.at);
        if now == 2 && game.sim.fields.get(*id).is_none() {
            s.goal = 0.0;
        }
        if now == 2 && s.good == Good::Salt && s.goal <= 0.0 && s.left <= 0.0 {
            gone.push(*id);
            continue;
        }
        let changed = now != s.sight || s.left != s.goal;
        s.left += (s.goal - s.left).clamp(-step, step);
        if s.good == Good::Glow {
            tend_vent(&mut commands, &stuff, s, now, &mut bodies, &mut puffs);
        } else if changed {
            if now != s.sight {
                commands.entity(s.body).insert((
                    MeshMaterial3d(stuff.salt[usize::from(now >= 2)].clone()),
                    if now == 0 { Visibility::Hidden } else { Visibility::Inherited },
                ));
            }
            let size = if s.left > 0.62 { 0 } else { 2 - usize::from(s.left > 0.27) };
            if size != s.size {
                s.size = size;
                commands.entity(s.body).insert(Mesh3d(forms.salt[id.0 as usize % forms.salt.len()][size].clone()));
            }
            if let Ok(mut at) = bodies.get_mut(s.body) {
                at.scale = salt_scale(*id, s.left, size);
            }
        }
        s.sight = now;
    }
    for id in gone {
        if let Some(s) = fields.rows.remove(&id) {
            clear(&mut commands, &s);
        }
    }
}
fn clear(commands: &mut Commands, s: &Shown) {
    for e in [Some(s.body), s.cracks].into_iter().flatten().chain(s.puffs.iter().copied()) {
        commands.entity(e).despawn();
    }
}
/// Within one of its shapes it still sinks a little with each load.
fn salt_scale(id: FieldId, left: f32, size: usize) -> Vec3 {
    let (low, high) = [(0.62, 1.0), (0.27, 0.62), (0.0, 0.27)][size.min(2)];
    let big = (0.92 + 0.16 * hash(id.0 as i32, 94, 0)) * (0.80 + 0.20 * smooth(low, high, left));
    if left <= 0.0 { Vec3::splat(0.001) } else { Vec3::new(big, big * (0.75 + 0.25 * smooth(low, high, left)), big) }
}

/// Puts a field on the screen for the first time.
fn raise(
    commands: &mut Commands,
    game: &Game,
    stuff: &Stuff,
    paints: &Paints,
    forms: &Forms,
    id: FieldId,
    field: &Field,
    share: f32,
) -> Shown {
    let mut at = sg_view::place(field.middle());
    at.y = sg_view::height(game.map(), field.middle());
    let turn = Quat::from_rotation_y(hash(id.0 as i32, 95, 0) * TAU);
    let mut s = Shown {
        good: field.good,
        at,
        body: Entity::PLACEHOLDER,
        cracks: None,
        puffs: Vec::new(),
        left: share,
        goal: share,
        used: field.used_by.is_some(),
        size: 0,
        // None of the true ones: the next look sets everything.
        sight: 9,
    };
    let place = Transform::from_translation(at).with_rotation(turn);
    if field.good == Good::Salt {
        s.size = if share > 0.62 { 0 } else { 2 - usize::from(share > 0.27) };
        let mesh = forms.salt[id.0 as usize % forms.salt.len()][s.size].clone();
        let place = place.with_scale(salt_scale(id, share, s.size));
        s.body = commands.spawn((Mesh3d(mesh), MeshMaterial3d(stuff.salt[1].clone()), place)).id();
        return s;
    }
    s.body = commands.spawn((Mesh3d(forms.vent.clone()), MeshMaterial3d(stuff.stone[1].clone()), place)).id();
    let shine = Glow { colour: Color::linear_rgb(0.55, 1.0, 0.18), reach: 7.5, power: 0.0, flicker: 0.35 };
    let light = Transform::from_translation(at + Vec3::Y * 0.9);
    // The light hangs over the hole, its shape on the ground.
    s.cracks = Some(
        commands
            .spawn((shine, light, Visibility::Inherited))
            .with_child((
                Mesh3d(forms.cracks.clone()),
                MeshMaterial3d(paints.glow.clone()),
                Transform::from_xyz(0.0, -0.9, 0.0).with_rotation(turn),
                NotShadowCaster,
            ))
            .id(),
    );
    s.puffs = (0..PUFFS)
        .map(|nr| {
            let puff = Puff { home: at + Vec3::Y * 0.5, nr: nr + id.0 * PUFFS, on: false };
            commands
                .spawn((puff, Mesh3d(forms.puff.clone()), MeshMaterial3d(stuff.puff.clone()), light, Visibility::Hidden, NotShadowCaster))
                .id()
        })
        .collect();
    s
}
fn tend_vent(
    commands: &mut Commands,
    stuff: &Stuff,
    s: &mut Shown,
    now: u8,
    bodies: &mut Query<&mut Transform>,
    puffs: &mut Query<&mut Puff>,
) {
    let on = now == 2 && !s.used && s.goal > 0.0;
    // `size` remembers whether it was on: 1 and 2, 0 for not yet drawn.
    let was = std::mem::replace(&mut s.size, 1 + usize::from(on));
    if was == s.size && now == s.sight {
        // Built upon it lies flat, so that nothing sticks out of the pump.
        if let Ok(mut at) = bodies.get_mut(s.body) {
            let y = if s.used { 0.3 } else { 1.0 };
            if at.scale.y != y {
                at.scale.y = y;
            }
        }
        return;
    }
    commands.entity(s.body).insert((
        MeshMaterial3d(stuff.stone[usize::from(now >= 2)].clone()),
        if now == 0 { Visibility::Hidden } else { Visibility::Inherited },
    ));
    if let Some(e) = s.cracks {
        let shine = Glow { colour: Color::linear_rgb(0.55, 1.0, 0.18), reach: 7.5, power: if on { 0.9 } else { 0.0 }, flicker: 0.35 };
        commands.entity(e).insert((shine, if on { Visibility::Inherited } else { Visibility::Hidden }));
    }
    // New ones do not exist before the next frame: ask again until they answer.
    let mut all = true;
    for e in &s.puffs {
        match puffs.get_mut(*e) {
            Ok(mut puff) => puff.on = on,
            Err(_) => all = false,
        }
    }
    if !all {
        s.size = 0;
    }
}

/// The gas rises, widens, leans with the wind and is gone.
pub fn blow(
    time: Res<Time>,
    options: Res<Options>,
    eye: Query<&Transform, (With<Eye>, Without<Puff>)>,
    mut puffs: Query<(&Puff, &mut Transform, &mut Visibility)>,
) {
    let Some(eye) = eye.iter().next() else { return };
    let t = time.elapsed_secs_wrapped();
    let most = [3, 6, PUFFS][usize::from(options.quality).min(2)];
    for (puff, mut at, mut visible) in &mut puffs {
        let nr = puff.nr % PUFFS;
        let on = puff.on && nr < most;
        visible.set_if_neq(if on { Visibility::Inherited } else { Visibility::Hidden });
        if !on {
            continue;
        }
        let chance = hash(puff.nr as i32, 96, 1);
        let age = (t / LIFE + nr as f32 / most as f32 + chance * 0.06).fract();
        let sway = (t * 0.8 + chance * 9.0).sin() * 0.12 + age * age * 1.1;
        at.translation = puff.home + Vec3::new(sway, age * 3.4, 0.25 * (t * 0.6 + chance * 5.0).cos() * age - 0.3 * age);
        at.rotation = eye.rotation;
        // It cannot fade by itself, so it comes and goes by size.
        at.scale = Vec3::splat((0.35 + 0.95 * age) * smooth(0.0, 0.18, age) * (1.0 - smooth(0.62, 1.0, age)));
    }
}
