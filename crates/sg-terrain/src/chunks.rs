//! Chunks on the screen: built when a game begins or the ground under them changes, the nearest first, a few each frame.

use crate::{
    decor,
    fog::{Fog, veil},
    ground::{self, Points},
    land::{CHUNK, Land},
    moss::{self, Wet},
    paint::{Stuff, ground_mesh, water_mesh},
    water,
};
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    light::NotShadowCaster,
    prelude::*,
};
use sg_shape::Shape;
use sg_view::{Game, Rig, STEP, TILE};

/// Chunks built in one frame: the first one of a game, and later ones.
const AT_ONCE: usize = 24;
const EACH_FRAME: usize = 3;
/// How much of its way wet ground goes in a second.
const SPREAD: f32 = 0.7;

/// The sheets of water hang under it; it goes up and down with the tide.
#[derive(Component)]
pub struct Sea;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layer {
    Ground,
    Water,
    Glint,
    FoamLow,
    FoamHigh,
    Film,
    Knobs,
    Buds,
}
const LAYERS: usize = 8;

#[derive(Default)]
struct Chunk {
    /// Its first tile. Those around the map have negative ones, or lie beyond its end.
    x: i32,
    z: i32,
    old: bool,
    /// The wet ground on it has changed; and when it was last drawn.
    old_moss: bool,
    moss_drawn: u32,
    layers: [Option<(Entity, Handle<Mesh>)>; LAYERS],
    points: Vec<Points>,
    /// The sheet without fog, and the fog it was last drawn with.
    water: Shape,
    water_fog: Vec<f32>,
}
impl Chunk {
    fn middle(&self) -> Vec3 {
        Vec3::new((self.x + CHUNK / 2) as f32, 0.0, (self.z + CHUNK / 2) as f32) * TILE
    }
}
#[derive(Resource, Default)]
pub struct Drawn {
    round: Option<u32>,
    changes: u32,
    land: Land,
    /// Chunks in a row, those around the map included.
    wide: i32,
    chunks: Vec<Chunk>,
    root: Option<Entity>,
    sea: Option<Entity>,
    wet: Wet,
    wet_goal: Vec<bool>,
    frame: u32,
}
impl Drawn {
    fn begin(&mut self, commands: &mut Commands, game: &Game) {
        if let Some(root) = self.root.take() {
            commands.entity(root).despawn();
        }
        let map = game.map();
        let land = Land::of(map);
        let (wide, high) = ((land.wide + CHUNK - 1) / CHUNK + 2, (land.high + CHUNK - 1) / CHUNK + 2);
        let chunk = |i: i32| Chunk { x: (i % wide - 1) * CHUNK, z: (i / wide - 1) * CHUNK, old: true, ..Chunk::default() };
        let root = commands.spawn((Transform::default(), Visibility::default())).id();
        let sea = commands.spawn((Sea, Transform::from_xyz(0.0, water::LOW, 0.0), Visibility::default(), ChildOf(root))).id();
        *self = Drawn {
            round: Some(game.round),
            changes: map.changes,
            wide,
            chunks: (0..wide * high).map(chunk).collect(),
            root: Some(root),
            sea: Some(sea),
            wet: Wet { wide: land.wide, high: land.high, now: vec![0.0; map.cells.len()] },
            wet_goal: vec![false; map.cells.len()],
            land,
            frame: 0,
        };
    }
    /// Every chunk within `reach` tiles of a tile.
    fn around(&mut self, x: i32, z: i32, reach: i32, mut mark: impl FnMut(&mut Chunk)) {
        for b in (z - reach).div_euclid(CHUNK) + 1..=(z + reach).div_euclid(CHUNK) + 1 {
            for a in (x - reach).div_euclid(CHUNK) + 1..=(x + reach).div_euclid(CHUNK) + 1 {
                if a >= 0
                    && a < self.wide
                    && b >= 0
                    && let Some(chunk) = self.chunks.get_mut((b * self.wide + a) as usize)
                {
                    mark(chunk);
                }
            }
        }
    }
    /// Wet ground moves on; what the player does not see now stays as he knew it.
    fn soak(&mut self, game: &Game, fog: &Fog, step: f32) {
        for (nr, cell) in game.map().cells.iter().enumerate() {
            let (x, z) = (nr as i32 % self.land.wide.max(1), nr as i32 / self.land.wide.max(1));
            let (Some(goal), Some(now)) = (self.wet_goal.get_mut(nr), self.wet.now.get_mut(nr)) else { break };
            if cell.wet != *goal && fog.tile(x, z) > 1.4 {
                *goal = cell.wet;
            }
            let to = if *goal { 1.0 } else { 0.0 };
            if *now != to {
                *now += (to - *now).clamp(-step, step);
                self.around(x, z, 1, |c| c.old_moss = true);
            }
        }
    }
}

pub fn draw(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    rig: Res<Rig>,
    fog: Res<Fog>,
    stuff: Res<Stuff>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: ResMut<Drawn>,
) {
    let drawn = &mut *drawn;
    let map = game.map();
    if map.cells.is_empty() {
        return;
    }
    let mut budget = EACH_FRAME;
    let mut step = SPREAD * time.delta_secs();
    if drawn.round != Some(game.round) {
        drawn.begin(&mut commands, &game);
        // What is wet when a game begins or is loaded has been so for long.
        (budget, step) = (AT_ONCE, 1.0);
    } else if drawn.changes != map.changes {
        drawn.changes = map.changes;
        for (x, z) in drawn.land.renew(map) {
            drawn.around(x, z, 2, |c| c.old = true);
        }
    }
    drawn.soak(&game, &fog, step);
    drawn.frame += 1;
    let (Some(root), Some(sea)) = (drawn.root, drawn.sea) else { return };
    let Drawn { land, chunks, wet, frame, .. } = drawn;

    let mut waiting: Vec<(f32, usize)> =
        chunks.iter().enumerate().filter(|(_, c)| c.old).map(|(i, c)| (c.middle().distance_squared(rig.focus), i)).collect();
    waiting.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i) in waiting.into_iter().take(budget) {
        let chunk = &mut chunks[i];
        let mut screen = Screen { commands: &mut commands, meshes: &mut meshes, stuff: &stuff, root, sea, size: fog.size() };
        let mut shape = Shape::default();
        chunk.points = ground::build(land, chunk.x, chunk.z, &mut shape);
        for z in chunk.z..chunk.z + CHUNK {
            for x in chunk.x..chunk.x + CHUNK {
                decor::tile(land, x, z, &mut shape);
            }
        }
        screen.set(chunk, Layer::Ground, &shape);
        screen.set(chunk, Layer::FoamLow, &water::foam(land, chunk.x, chunk.z, water::LOW));
        screen.set(chunk, Layer::FoamHigh, &water::foam(land, chunk.x, chunk.z, water::HIGH));
        chunk.water = water::sheet(land, chunk.x, chunk.z);
        chunk.water_fog.clear();
        (chunk.old, chunk.old_moss) = (false, true);
    }
    // The wet ground: whoever has waited longest. While it spreads every chunk gets its turn a few times a second.
    let turns = if budget == AT_ONCE { AT_ONCE } else { 1 };
    for _ in 0..turns {
        let next = chunks.iter_mut().filter(|c| c.old_moss && !c.old).min_by_key(|c| c.moss_drawn);
        let Some(chunk) = next.filter(|c| c.moss_drawn == 0 || *frame - c.moss_drawn > 5) else { break };
        let moss = moss::build(land, wet, chunk.x, chunk.z, &chunk.points);
        let mut screen = Screen { commands: &mut commands, meshes: &mut meshes, stuff: &stuff, root, sea, size: fog.size() };
        screen.set(chunk, Layer::Film, &moss.film);
        screen.set(chunk, Layer::Knobs, &moss.knobs);
        screen.set(chunk, Layer::Buds, &moss.buds);
        (chunk.old_moss, chunk.moss_drawn) = (false, *frame);
    }
    // Water carries the fog in its corners: drawn again where that has changed, a third of the chunks each frame.
    for (nr, chunk) in chunks.iter_mut().enumerate() {
        if chunk.water.is_empty() || ((nr as u32 + *frame) % 3 != 0 && !chunk.water_fog.is_empty()) {
            continue;
        }
        let (x, z, fog) = (chunk.x, chunk.z, &*fog);
        let now = (-1..=CHUNK).flat_map(|b| (-1..=CHUNK).map(move |a| (a, b))).map(|(a, b)| fog.tile(x + a, z + b));
        if chunk.water_fog.iter().copied().eq(now.clone()) {
            continue;
        }
        chunk.water_fog = now.collect();
        let mesh = water_mesh(&chunk.water, chunk.middle(), |p| veil(fog.at(p[0], p[2])));
        let mut screen = Screen { commands: &mut commands, meshes: &mut meshes, stuff: &stuff, root, sea, size: fog.size() };
        screen.show(chunk, Layer::Water, mesh);
        if chunk.layers[Layer::Glint as usize].is_none()
            && let Some((_, handle)) = chunk.layers[Layer::Water as usize].clone()
        {
            let entity = screen.spawn(chunk.middle(), Layer::Glint, handle.clone());
            chunk.layers[Layer::Glint as usize] = Some((entity, handle));
        }
    }
}

/// What is needed to put a layer of a chunk on the screen.
struct Screen<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    stuff: &'a Stuff,
    root: Entity,
    sea: Entity,
    size: Vec2,
}
impl Screen<'_, '_, '_> {
    fn set(&mut self, chunk: &mut Chunk, layer: Layer, shape: &Shape) {
        if shape.is_empty() {
            if let Some((entity, _)) = chunk.layers[layer as usize].take() {
                self.commands.entity(entity).despawn();
            }
            return;
        }
        let mesh = ground_mesh(shape, chunk.middle(), self.size);
        self.show(chunk, layer, mesh);
    }
    fn show(&mut self, chunk: &mut Chunk, layer: Layer, mesh: Mesh) {
        if let Some((_, handle)) = &chunk.layers[layer as usize] {
            _ = self.meshes.insert(handle, mesh);
            return;
        }
        let handle = self.meshes.add(mesh);
        let entity = self.spawn(chunk.middle(), layer, handle.clone());
        chunk.layers[layer as usize] = Some((entity, handle));
    }
    fn spawn(&mut self, at: Vec3, layer: Layer, handle: Handle<Mesh>) -> Entity {
        let s = self.stuff;
        let paint = match layer {
            Layer::Ground | Layer::Knobs => &s.ground,
            Layer::Water => &s.sea,
            Layer::Glint => &s.glint,
            Layer::FoamLow => &s.foam[0],
            Layer::FoamHigh => &s.foam[1],
            Layer::Film => &s.moss,
            Layer::Buds => &s.buds,
        };
        let floats = matches!(layer, Layer::Water | Layer::Glint);
        let half = CHUNK as f32 * TILE / 2.0 + 1.5;
        let high = if floats { 3.2 * STEP } else { 3.0 * STEP + 6.0 };
        let mut entity = self.commands.spawn((
            Mesh3d(handle),
            MeshMaterial3d(paint.clone()),
            Transform::from_translation(at),
            Aabb::from_min_max(Vec3::new(-half, -3.5, -half), Vec3::new(half, high, half)),
            NoAutoAabb,
            ChildOf(if floats { self.sea } else { self.root }),
        ));
        if !matches!(layer, Layer::Ground) {
            entity.insert(NotShadowCaster);
        }
        entity.id()
    }
}

/// The sea comes and goes, and never lies quite still.
pub fn swell(time: Res<Time>, game: Res<Game>, mut sea: Query<&mut Transform, With<Sea>>) {
    let t = time.elapsed_secs_wrapped();
    let tide = &game.sim.tide;
    let y = water::height(tide.level as f32) + 0.018 * (t * 0.9).sin() + 0.010 * (t * 1.7).sin();
    for mut at in &mut sea {
        at.translation.y = y;
    }
}
