//! Two meshes made anew in each frame: marks on the ground, and all signs over heads. Two draws for any number.

use crate::{
    above::{self, Look},
    marks,
    signs::Pen,
    stage::{Figure, Lens, Who},
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
};
use sg_shape::{Ink, Shape, ink};
use sg_view::{Chosen, Eye, Game, Mode, Options, Pointer, TILE, height, pos_at};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    Floor,
    Over,
}

pub fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let paint = StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, fog_enabled: false, ..default() };
    for (sheet, paint) in [(Sheet::Floor, StandardMaterial { depth_bias: 2.0, ..paint.clone() }), (Sheet::Over, paint)] {
        commands.spawn((
            sheet,
            Mesh3d(meshes.add(sg_view::mesh(nothing()))),
            MeshMaterial3d(materials.add(paint)),
            Transform::default(),
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}
/// An empty mesh is more trouble than one with a triangle that nobody sees.
fn nothing() -> Shape {
    let mut s = Shape::default();
    marks::fan(&mut s, [Vec3::ZERO; 3], [[0.0; 4]; 3]);
    s
}

pub fn draw(
    game: Res<Game>,
    mode: Res<Mode>,
    time: Res<Time>,
    options: Res<Options>,
    pointer: Res<Pointer>,
    chosen: Res<Chosen>,
    keys: Res<ButtonInput<KeyCode>>,
    mut meshes: ResMut<Assets<Mesh>>,
    eye: Single<(&Transform, &Projection), (With<Eye>, Without<Sheet>)>,
    figures: Query<(Entity, &Figure)>,
    mut sheets: Query<(&Sheet, &Mesh3d, &mut Transform, &mut Visibility)>,
    mut order: Local<Vec<(f32, Entity)>>,
) {
    let on = *mode != Mode::Title;
    let (mut floor, mut over) = (nothing(), nothing());
    let (eye, projection) = *eye;
    let from = eye.translation;
    let (ahead, right, up) = (*eye.forward(), *eye.right(), *eye.up());
    // See-through things are drawn far ones first, by the middle of their mesh: so marks come after the water and signs after marks.
    let (low, base) = (from + ahead * 6.0, from + ahead * 0.5);
    if on {
        let lens = Lens::new(eye, projection);
        order.clear();
        order.extend(figures.iter().filter(|(_, f)| f.shown && lens.sees(f.at, 4.0)).map(|(e, f)| (f.at.distance(from), e)));
        order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let every = keys.pressed(KeyCode::AltLeft);
        for (far, e) in order.iter() {
            let Ok((_, f)) = figures.get(*e) else { continue };
            // The ring goes round what one sees, not round what the rules count with.
            let wide = if f.building { f.wide } else { f.wide.max(f.room * 0.92) } * f.size;
            // Without real shadows everybody gets a spot, so that they stand on the ground.
            let foot = Vec3::new(f.at.x, f.ground, f.at.z);
            let ground = ground(&game, foot, low, wide * 1.4);
            if f.flies {
                marks::shadow(&mut floor, foot - low, wide * 1.35, 0.42, &ground);
            } else if options.quality == 0 && !f.building {
                marks::shadow(&mut floor, foot - low, wide * 1.3, 0.34, &ground);
            }
            let one = (*far / 26.0).powf(0.7).clamp(0.5, 1.8);
            let head = f.at + Vec3::Y * (f.hop + f.tall * f.size + 0.3) - base;
            let mut pen = Pen { s: &mut over, at: head, right, up, one };
            match f.who {
                Some(Who::Unit(id)) => {
                    let Some(u) = game.sim.units.get(id) else { continue };
                    let Some(kind) = game.rules.kinds.get(usize::from(u.kind.0)) else { continue };
                    let look =
                        Look { chosen: chosen.units.contains(&id), hover: pointer.unit == Some(id) && !pointer.on_panel, all: every };
                    if !f.building && !look.chosen && !look.hover {
                        // Whose it is, in the thick of a fight, too: strongest under those of others.
                        let strength = if u.player == game.me && !game.all_seeing { 0.24 } else { 0.42 } * if f.flies { 0.55 } else { 1.0 };
                        marks::aura(&mut floor, foot - low, wide * 0.95, marks::owner(u.player.0), strength, &ground);
                    }
                    if u.age > 1 && !f.building {
                        marks::aura(&mut floor, foot - low, wide * 1.15, ink(0x35E0D0), 0.22, &ground);
                    }
                    if look.chosen || look.hover {
                        let c = side(&game, u.player);
                        let strength = if look.chosen { 1.0 } else { 0.5 };
                        match kind.size.filter(|_| !u.rig.packed) {
                            Some((w, h)) => {
                                let half = |n: u8| f32::from(n) * TILE * 0.5 - 0.05;
                                marks::corners(&mut floor, foot - low, (half(w), half(h)), c, strength, &ground);
                            }
                            None => marks::ring(&mut floor, foot - low, wide * 1.15 + 0.1, c, strength, &ground),
                        }
                    }
                    above::unit(&mut pen, &game, u, kind, look, wide, time.elapsed_secs() + (id.0 % 100) as f32 * 0.37);
                }
                Some(Who::Wreck(id)) => {
                    let Some(w) = game.sim.wrecks.get(id) else { continue };
                    if pointer.wreck == Some(id) && !pointer.on_panel {
                        marks::ring(&mut floor, foot - low, wide * 1.15 + 0.1, ink(0xFFC24A), 0.7, &ground);
                    }
                    if w.started > 0 {
                        // A wreck is lower than the machine was.
                        pen.at -= Vec3::Y * f.tall * f.size * 0.4;
                        above::wreck(&mut pen, w.started, time.elapsed_secs());
                    }
                }
                _ => {}
            }
        }
    }
    for (sheet, mesh, mut spot, mut visible) in &mut sheets {
        let wish = if on { Visibility::Visible } else { Visibility::Hidden };
        if *visible != wish {
            *visible = wish;
        }
        if !on {
            continue;
        }
        let (at, shape) = if *sheet == Sheet::Floor { (low, &mut floor) } else { (base, &mut over) };
        spot.translation = at;
        let shape = std::mem::take(shape);
        if let Some(mut m) = meshes.get_mut(&mesh.0) {
            *m = sg_view::mesh(shape);
        }
    }
}

/// Green is mine, yellow a friend's, red an enemy's.
fn side(game: &Game, player: sg_view::c::PlayerId) -> Ink {
    let team = |p: sg_view::c::PlayerId| game.sim.players.get(usize::from(p.0)).map(|p| p.team);
    ink(match () {
        _ if player == game.me => 0x7CFF7A,
        _ if team(player) == team(game.me) => 0xFFE25A,
        _ => 0xFF5140,
    })
}

/// The ground round a place, a little raised; for places relative to `low`. Mostly it is flat, and then there is nothing to look up.
fn ground(game: &Game, at: Vec3, low: Vec3, r: f32) -> impl Fn(Vec3) -> f32 {
    let look = |p: Vec3| height(&game.sim.map, pos_at(p));
    let flat = [(r, r), (r, -r), (-r, r), (-r, -r)].iter().all(|(x, z)| (look(at + Vec3::new(*x, 0.0, *z)) - at.y).abs() < 0.01);
    move |p: Vec3| {
        let y = if flat { at.y } else { height(&game.sim.map, pos_at(p + low)).clamp(at.y - 0.8, at.y + 0.8) };
        y + 0.07 - low.y
    }
}
