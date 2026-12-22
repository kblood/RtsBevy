//! Places. A tile is 2 world units (metres); x is east, z is south, y is up. The models have true size and look along +z.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use sg_contract::{Ground, Map, ONE, Pos, Rules, Tile, Unit};
use sg_shape::Shape;

/// Width of a tile in metres.
pub const TILE: f32 = 2.0;
/// Height of one level of the ground, how deep a basin lies, and how high flyers fly over the ground below them.
pub const STEP: f32 = 2.4;
pub const BASIN: f32 = 0.7;
pub const AIR: f32 = 5.5;

pub fn metres(parts: i32) -> f32 {
    parts as f32 * TILE / ONE as f32
}
pub fn place(p: Pos) -> Vec3 {
    Vec3::new(metres(p.x), 0.0, metres(p.y))
}
/// The middle of a tile, at height 0; see [`height`].
pub fn middle(t: Tile) -> Vec3 {
    place(t.middle())
}
/// The tile under a place; the caller checks it against the map with [`crate::Game::inside`].
pub fn tile_at(p: Vec3) -> Option<(i32, i32)> {
    p.is_finite().then(|| ((p.x / TILE).floor() as i32, (p.z / TILE).floor() as i32))
}
pub fn pos_at(p: Vec3) -> Pos {
    Pos { x: (p.x / TILE * ONE as f32) as i32, y: (p.z / TILE * ONE as f32) as i32 }
}
/// The turn that lets a model look the way of `look`.
pub fn facing(look: Pos) -> Quat {
    if look == Pos::default() { Quat::IDENTITY } else { Quat::from_rotation_y((look.x as f32).atan2(look.y as f32)) }
}
/// Between two places of consecutive ticks.
pub fn between(was: Pos, at: Pos, part: f32) -> Vec3 {
    place(was).lerp(place(at), part)
}
/// A mesh with vertex colours; draw it with one of [`crate::Paints`].
pub fn mesh(s: Shape) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, s.colours)
        .with_inserted_indices(Indices::U32(s.corners))
}

/// Height of the ground at a place, ramps and basins included: for everything that stands on it. `sg-terrain` draws the same.
pub fn height(map: &Map, p: Pos) -> f32 {
    let t = p.tile();
    let Some(cell) = map.get(t) else { return 0.0 };
    let base = f32::from(cell.level) * STEP;
    if cell.ramp {
        // Rises towards the side where the higher level is, over as many ramp tiles as lie in a row.
        let rise = |dx: i32, dy: i32| {
            let mut n = 0;
            loop {
                n += 1;
                let next = map.at(i32::from(t.x) + dx * n, i32::from(t.y) + dy * n)?;
                let c = map[next];
                if !c.ramp {
                    return (c.level != cell.level).then_some((n - 1, c.level > cell.level));
                }
                if n > 8 {
                    return None;
                }
            }
        };
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some((ahead, true)) = rise(dx, dy) {
                let mut behind = 0;
                while behind < 8
                    && map.at(i32::from(t.x) - dx * (behind + 1), i32::from(t.y) - dy * (behind + 1)).is_some_and(|b| map[b].ramp)
                {
                    behind += 1;
                }
                let along = if dx != 0 { p.x.rem_euclid(ONE) } else { p.y.rem_euclid(ONE) } as f32 / ONE as f32;
                let along = if dx + dy > 0 { along } else { 1.0 - along };
                return base + STEP * (behind as f32 + along) / (behind + ahead + 1) as f32;
            }
        }
        return base + STEP / 2.0;
    }
    match cell.ground {
        Ground::Basin => base - BASIN,
        Ground::Deep => base - 2.0 * BASIN,
        _ => base,
    }
}
/// Where a unit is drawn: between the ticks, on the ground or in the air.
pub fn spot(map: &Map, rules: &Rules, u: &Unit, part: f32) -> Vec3 {
    let mut at = between(u.was, u.at, part);
    at.y = height(map, pos_at(at)).max(if rules.kind(u.kind).flies { 0.0 } else { f32::MIN });
    if rules.kind(u.kind).flies {
        at.y += AIR;
    }
    at
}
