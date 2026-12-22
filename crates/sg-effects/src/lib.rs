//! Everything that flies, flashes, burns and bursts.
//!
//! All that is small lies in one flat pool (`pool.rs`) and is drawn as two meshes that are written anew each frame: one covers what is
//! behind it, one adds its light. Only the bodies of shots are entities, taken from a stock. Nothing here is ever read by the simulation.

#![forbid(unsafe_code)]

mod basics;
mod draw;
mod events;
mod falls;
mod feats;
mod flows;
mod guides;
mod hits;
mod life;
mod looks;
mod marks;
mod pool;
mod shots;
mod stage;
mod wonders;
mod zones;

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::{NoAutoAabb, NoFrustumCulling},
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use draw::Brush;
use guides::{TAP, Tap};
use looks::Looks;
use pool::Lamp;
use sg_shape::Shape;
use sg_view::{Chosen, Eye, Game, Glow, Marked, Mode, Options, Paints, Rig, Show};
use shots::{Flying, Quiver};
use stage::{Bones, Effects, Stage};

pub struct EffectsPlugin;
impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Effects>()
            .add_systems(Startup, (set_up, shots::load))
            .add_systems(Update, (step, events::hear, shots::fly, follow, shine, shake, paint).chain().in_set(Show::Effects));
    }
}

/// One of the two meshes: whether it adds its light.
#[derive(Component)]
struct Canvas {
    add: bool,
}
/// A light that is lent to whatever flashes; never made or removed during the game.
#[derive(Component)]
struct Lent;
const LENT: usize = 14;

fn set_up(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, paints: Res<Paints>) {
    for (add, paint) in [(false, &paints.ghost), (true, &paints.spark)] {
        let mut empty = Shape::default();
        nothing(&mut empty);
        // It stays in both worlds, because it is written again and again.
        let usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, usage)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, empty.places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, empty.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, empty.colours)
            .with_inserted_indices(Indices::U32(empty.corners));
        commands.spawn((
            Canvas { add },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paint.clone()),
            Transform::default(),
            NoFrustumCulling,
            NoAutoAabb,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
    for _ in 0..LENT {
        let glow = Glow { colour: Color::WHITE, reach: 6.0, power: 0.0, flicker: 0.0 };
        commands.spawn((Lent, glow, Transform::from_xyz(0.0, -50.0, 0.0)));
    }
}
/// A mesh without any corner makes the engine complain: a triangle without size.
fn nothing(s: &mut Shape) {
    draw::tri(s, [Vec3::ZERO; 3], [[0.0; 4]; 3]);
}

/// Lets time pass, and forgets everything when another game begins.
fn step(
    time: Res<Time>,
    game: Res<Game>,
    mode: Res<Mode>,
    options: Res<Options>,
    rig: Res<Rig>,
    mut quiver: ResMut<Quiver>,
    mut bodies: Query<&mut Visibility, With<Flying>>,
    mut marked: MessageReader<Marked>,
    mut fx: ResMut<Effects>,
) {
    let fx = &mut *fx;
    let round = (*mode != Mode::Title).then_some(game.round);
    if fx.round != round {
        fx.round = round;
        fx.pool.clear();
        fx.later.clear();
        fx.flows.clear();
        fx.taps.clear();
        fx.beacons.clear();
        shots::rest(fx, &mut quiver, &mut bodies);
        if round.is_some() {
            fx.looks = Looks::new(&game.rules, &game.sheets);
        }
    }
    let speed = match *mode {
        Mode::Paused => 0.0,
        Mode::Play => game.speed as f32 / 100.0,
        Mode::Title | Mode::Over => 1.0,
    };
    let quality = usize::from(options.quality).min(2);
    fx.pool.most = [1500, 4000, 8000][quality];
    fx.pool.rich = [0.45, 1.0, 1.6][quality];
    fx.pool.calm = options.calm;
    let real = time.delta_secs().min(0.1);
    fx.pool.step(real * speed);
    // Orders may be given while the game stands still.
    for t in &mut fx.taps {
        t.age += real;
    }
    fx.taps.retain(|t| t.age < TAP);
    if round.is_some() {
        guides::watch(&mut fx.beacons, &game, real);
    }
    let stage = Stage::new(&game, &rig);
    for m in marked.read() {
        if round.is_some() && fx.taps.len() < 12 {
            fx.taps.push(Tap { at: stage.floor(m.at), hostile: m.hostile, age: 0.0 });
        }
    }
}

/// What lasts: it is read from the state of the game anew in each frame.
fn follow(game: Res<Game>, mode: Res<Mode>, rig: Res<Rig>, mut bones: Bones, mut fx: ResMut<Effects>) {
    // While all stands still, what is drawn for one frame only must be drawn all the same.
    if *mode == Mode::Title {
        return;
    }
    let stage = Stage::new(&game, &rig);
    let fx = &mut *fx;
    flows::run(fx, &stage, &mut bones);
    life::all(fx, &stage, &mut bones);
    zones::zones(&mut fx.pool, &stage);
    zones::sea(&mut fx.pool, &stage);
}
/// Gives the strongest lamps of the pool one of the lent lights each. A light stays with what is near its place, and goes out slowly:
/// `ug-terrain` needs a moment to notice it.
fn shine(time: Res<Time>, fx: Res<Effects>, mut lent: Query<(&mut Glow, &mut Transform), With<Lent>>, mut sorted: Local<Vec<(f32, Lamp)>>) {
    let strength = |l: &Lamp| if l.life > 0.0 { l.power * (1.0 - (l.age / l.life).clamp(0.0, 1.0).powi(2)) } else { l.power };
    sorted.clear();
    sorted.extend(fx.pool.lamps.iter().map(|l| (strength(l), *l)));
    sorted.sort_by(|a, b| b.0.total_cmp(&a.0));
    sorted.truncate(LENT);
    let fades = (-5.0 * time.delta_secs()).exp();
    let set = |glow: &mut Glow, at: &mut Transform, (power, l): (f32, Lamp)| {
        let most = l.ink[0].max(l.ink[1]).max(l.ink[2]).max(0.01);
        glow.colour = Color::linear_rgb(l.ink[0] / most, l.ink[1] / most, l.ink[2] / most);
        glow.reach = l.reach;
        glow.power = power.max(glow.power * fades);
        at.translation = l.at;
    };
    // First those that burn already.
    for (mut glow, mut at) in &mut lent {
        if glow.power <= 0.0 {
            continue;
        }
        match sorted.iter().position(|s| s.1.at.distance_squared(at.translation) < 4.0) {
            Some(nr) => {
                let lamp = sorted.remove(nr);
                set(&mut glow, &mut at, lamp);
            }
            None => glow.power = if glow.power * fades < 0.03 { 0.0 } else { glow.power * fades },
        }
    }
    for (mut glow, mut at) in &mut lent {
        if glow.power <= 0.0 {
            if sorted.is_empty() {
                break;
            }
            // The strongest stands first.
            let lamp = sorted.remove(0);
            set(&mut glow, &mut at, lamp);
        }
    }
}

fn shake(mut fx: ResMut<Effects>, mut rig: ResMut<Rig>) {
    if fx.pool.shakes.is_empty() {
        return;
    }
    let far = rig.far * 1.4 + 8.0;
    let sum: f32 = fx.pool.shakes.iter().map(|(at, how)| how * (1.0 - at.distance(rig.focus) / far).max(0.0)).sum();
    fx.pool.shakes.clear();
    // Many small ones never add up to an earthquake.
    if sum > 0.0 {
        rig.shake = (rig.shake + sum).min(rig.shake.max(0.8));
    }
}

/// Writes both meshes. The buffers change places with those of the meshes, so that nothing is made anew.
fn paint(
    options: Res<Options>,
    game: Res<Game>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    time: Res<Time>,
    chosen: Res<Chosen>,
    eye: Single<&Transform, (With<Eye>, Without<Canvas>)>,
    fx: Res<Effects>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut canvases: Query<(&Canvas, &Mesh3d, &mut Transform), Without<Eye>>,
    mut brush: Local<Brush>,
) {
    let brush = &mut *brush;
    brush.empty();
    brush.eye = eye.translation;
    brush.right = *eye.right();
    brush.up = *eye.up();
    brush.ahead = *eye.forward();
    brush.fine = options.quality >= 2;
    let now = fx.pool.now;
    if *mode != Mode::Title {
        let (stage, now) = (Stage::new(&game, &rig), time.elapsed_secs_wrapped());
        guides::reaches(&stage, &chosen, now, &mut brush.ghost);
        guides::beacons(&stage, &fx.beacons, now, brush);
    }
    for m in fx.pool.marks.iter().chain(&fx.pool.moments) {
        marks::mark(m, now, brush);
    }
    for b in &fx.pool.bits {
        draw::bit(b, brush);
    }
    guides::taps(&fx.taps, brush);
    for (canvas, mesh, mut at) in &mut canvases {
        let Some(mut mesh) = meshes.get_mut(&mesh.0) else { continue };
        // Both lie right before the eye: over every pane of water; and light after dust.
        let origin = brush.eye + brush.ahead * if canvas.add { 0.5 } else { 1.0 };
        at.translation = origin;
        let s = brush.on(canvas.add);
        nothing(s);
        for p in &mut s.places {
            *p = [p[0] - origin.x, p[1] - origin.y, p[2] - origin.z];
        }
        swap(&mut mesh, s);
    }
}
fn swap(mesh: &mut Mesh, s: &mut Shape) {
    if let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        std::mem::swap(v, &mut s.places);
    }
    if let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) {
        std::mem::swap(v, &mut s.normals);
    }
    if let Some(VertexAttributeValues::Float32x4(v)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) {
        std::mem::swap(v, &mut s.colours);
    }
    if let Some(Indices::U32(v)) = mesh.indices_mut() {
        std::mem::swap(v, &mut s.corners);
    }
}
