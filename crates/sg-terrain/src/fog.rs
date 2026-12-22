//! What the player knows of the map, as a small picture that the materials of the ground take as their colour: never seen is dark blue,
//! known is dim, seen now is clear. So nothing lies over the ground, and nothing tall is hidden by it.

use crate::look::smooth;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use sg_view::{Game, Mode, TILE};

/// Seconds between two steps, and how much of the way to the truth each step goes.
const PAUSE: f32 = 0.08;
const EASE: f32 = 0.24;

#[derive(Resource, Default)]
pub struct Fog {
    round: Option<u32>,
    wide: i32,
    high: i32,
    /// By tile, 0 never seen to 2 seen now; softened.
    now: Vec<f32>,
    goal: Vec<f32>,
    wait: f32,
    /// Grows with each change.
    pub turn: u32,
    pub image: Handle<Image>,
}
impl Fog {
    /// 0 to 2 for a tile; beyond the edge the last ones go on.
    pub fn tile(&self, x: i32, z: i32) -> f32 {
        let (x, z) = (x.clamp(0, (self.wide - 1).max(0)), z.clamp(0, (self.high - 1).max(0)));
        self.now.get((z * self.wide + x) as usize).copied().unwrap_or(0.0)
    }
    /// The same between the tiles, as the picture shows it.
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let (x, z) = (x / TILE - 0.5, z / TILE - 0.5);
        let (x0, z0) = (x.floor(), z.floor());
        let t = |a: i32, b: i32| self.tile(x0 as i32 + a, z0 as i32 + b);
        let near = t(0, 0) + (t(1, 0) - t(0, 0)) * (x - x0);
        let far = t(0, 1) + (t(1, 1) - t(0, 1)) * (x - x0);
        near + (far - near) * (z - z0)
    }
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.wide.max(1) as f32, self.high.max(1) as f32) * TILE
    }
}
/// What is left of a colour, and in alpha whether things that shine or lie over the ground are seen at all.
pub fn veil(v: f32) -> [f32; 4] {
    let (known, clear) = (smooth(0.1, 1.0, v), smooth(1.0, 1.9, v));
    let one = |never: f32, dim: f32| never + (dim - never) * known + (1.0 - dim) * clear;
    [one(0.016, 0.36), one(0.030, 0.40), one(0.085, 0.54), known]
}

/// 0 to 2 for each tile, straight from the game.
fn truth(game: &Game, mode: Mode, nr: usize) -> f32 {
    // On the title and before the first tick everything lies open.
    let known = game.sim.known.get(usize::from(game.me.0)).map(|k| &k.tiles);
    if game.all_seeing || mode == Mode::Title || known.is_none_or(Vec::is_empty) {
        return 2.0;
    }
    known.and_then(|k| k.get(nr)).map_or(0.0, |v| f32::from(*v))
}
/// Each tile a little like its neighbours: no corners.
fn soften(v: &mut [f32], wide: usize, high: usize) {
    for (step, count, lines, next) in [(1, wide, high, wide), (wide, high, wide, 1)] {
        let old = v.to_vec();
        for line in 0..lines {
            for i in 0..count {
                let at = |i: usize| old[line * next + i * step];
                v[line * next + i * step] = at(i.saturating_sub(1)) * 0.25 + at(i) * 0.5 + at((i + 1).min(count - 1)) * 0.25;
            }
        }
    }
}

pub fn watch(time: Res<Time>, game: Res<Game>, mode: Res<Mode>, mut fog: ResMut<Fog>, mut images: ResMut<Assets<Image>>) {
    let fresh = fog.round != Some(game.round);
    fog.wait -= time.delta_secs();
    if !fresh && fog.wait > 0.0 {
        return;
    }
    fog.wait = PAUSE;
    let map = game.map();
    let (wide, high) = (usize::from(map.wide), usize::from(map.high));
    if wide == 0 || high == 0 {
        return;
    }
    let fog = &mut *fog;
    let mut goal = std::mem::take(&mut fog.goal);
    goal.clear();
    goal.extend((0..wide * high).map(|nr| truth(&game, *mode, nr)));
    soften(&mut goal, wide, high);
    fog.goal = goal;
    if fresh {
        (fog.wide, fog.high) = (wide as i32, high as i32);
        fog.now.clone_from(&fog.goal);
    } else {
        let mut changed = false;
        for (now, goal) in fog.now.iter_mut().zip(&fog.goal) {
            let way = goal - *now;
            if way != 0.0 {
                changed = true;
                *now = if way.abs() < 0.02 { *goal } else { *now + way * EASE };
            }
        }
        if !changed {
            return;
        }
    }
    fog.turn += 1;
    let bytes: Vec<u8> = fog.now.iter().flat_map(|v| veil(*v).map(|c| (c * 255.0 + 0.5) as u8)).collect();
    if fresh {
        fog.round = Some(game.round);
        let size = Extent3d { width: wide as u32, height: high as u32, depth_or_array_layers: 1 };
        let mut image = Image::new(size, TextureDimension::D2, bytes, TextureFormat::Rgba8Unorm, RenderAssetUsages::all());
        // Beyond the edge of the map the last tiles go on: the usual way of a sampler.
        image.sampler = ImageSampler::linear();
        fog.image = images.add(image);
    } else if let Some(mut image) = images.get_mut(&fog.image) {
        image.data = Some(bytes);
    }
}
