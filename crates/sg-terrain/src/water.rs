//! The sea: one level sheet for each chunk that rises and falls with the tide. The basins fill because the sheet comes up through their
//! floor; at low tide only their pools stay wet. Foam lies along both shores.

use crate::ground::SIDES;
use crate::land::{CHUNK, Land, Lot, STEPS};
use crate::look::{blend, cloud, hash, outside, smooth};
use bevy::math::Vec3;
use sg_contract::Ground;
use sg_shape::{Ink, Shape, alpha, ink};
use sg_view::{BASIN, TILE};

/// Height of the water against the level of the ground beside it, at low and at high tide.
pub const LOW: f32 = -BASIN - 0.07;
pub const HIGH: f32 = -0.24;

/// The same for `World::tide.level`, 0 to 1000.
pub fn height(level: f32) -> f32 {
    LOW + (HIGH - LOW) * smooth(0.0, 1000.0, level)
}

/// Pieces of a tile along a side.
const PIECES: i32 = 2;

pub fn sheet(land: &Land, x0: i32, z0: i32) -> Shape {
    let mut out = Shape::default();
    for z in z0..z0 + CHUNK {
        for x in x0..x0 + CHUNK {
            let lot = land.at(x, z);
            if lot.water() {
                piece(land, x, z, &lot, &mut out);
            }
        }
    }
    out
}
fn piece(land: &Land, x: i32, z: i32, lot: &Lot, out: &mut Shape) {
    let y = lot.base();
    // It reaches a little under the crooked shore, but never out of a cliff.
    let under = |a: i32, b: i32| {
        let l = land.at(x + a, z + b);
        if !l.water() && l.base() > y - 0.1 { 0.35 } else { 0.0 }
    };
    let (west, east, north, south) = (under(-1, 0), under(1, 0), under(0, -1), under(0, 1));
    let edge = |i: i32, low: f32, high: f32| match i {
        0 => -low,
        PIECES => TILE + high,
        _ => i as f32 * TILE / PIECES as f32,
    };
    let first = out.places.len() as u32;
    for j in 0..=PIECES {
        for i in 0..=PIECES {
            let p = Vec3::new(x as f32 * TILE + edge(i, west, east), y, z as f32 * TILE + edge(j, north, south));
            out.places.push(p.into());
            out.normals.push([0.0, 1.0, 0.0]);
            out.colours.push(colour(land, p));
        }
    }
    let wide = PIECES as u32 + 1;
    for j in 0..PIECES as u32 {
        for i in 0..PIECES as u32 {
            let n = first + j * wide + i;
            out.corners.extend([n, n + wide, n + wide + 1, n, n + wide + 1, n + 1]);
        }
    }
}
/// Turquoise and clear over the basins and along the shore, dark and closed over the deep. By place alone, so that tiles meet.
fn colour(land: &Land, p: Vec3) -> Ink {
    let shore = land.far(p.x, p.z, 2, |l| l.cell.ground != Ground::Deep);
    let dry = land.far(p.x, p.z, 1, |l| !l.water());
    let spot = cloud(p.x, p.z, 0.13, 61);
    let shallow = alpha(blend(ink(0x7FDCCB), ink(0x3DB3AE), smooth(0.0, 1.8, dry)), 0.40 + 0.16 * smooth(0.0, 1.5, dry));
    let deep = alpha(blend(ink(0x0F5570), ink(0x0A3D5C), spot), 0.93);
    let c = blend(shallow, deep, smooth(0.0, 3.4, shore + 0.6 * (spot - 0.5)));
    outside(c, land.outside(p))
}

/// Foam where the water ends when it stands at `level` over the ground of its tile. With `LOW` it lies along the deep, with `HIGH` along
/// the land.
pub fn foam(land: &Land, x0: i32, z0: i32, level: f32) -> Shape {
    let mut out = Shape::default();
    for z in z0..z0 + CHUNK {
        for x in x0..x0 + CHUNK {
            let lot = land.at(x, z);
            if !lot.water() || (level < -BASIN && lot.cell.ground != Ground::Deep) {
                continue;
            }
            let y = lot.base() + level;
            for side in &SIDES {
                let to = land.at(x + side.to.0, z + side.to.1);
                if to.cell.ground == lot.cell.ground && to.cell.level == lot.cell.level {
                    continue;
                }
                // Where the bank goes through the water, and the way out to the sea from there.
                let end = |k: i32| {
                    let (i, j) = side.net(x, z, k);
                    let (a, b) = (land.point(x, z, i, j), land.point(x, z, i - side.to.0, j - side.to.1));
                    let t = (a.y - y) / (a.y - b.y).max(0.01);
                    if a.y <= y || b.y >= y || !(0.0..=1.0).contains(&t) {
                        return None;
                    }
                    let at = a.lerp(b, t);
                    let way = Vec3::new(-side.to.0 as f32, 0.0, -side.to.1 as f32);
                    let wide = 0.16 + 0.42 * hash(i, 62, j) * cloud(at.x, at.z, 0.5, 63) * 2.0;
                    Some((Vec3::new(at.x, y + 0.012, at.z), way, wide))
                };
                for k in 0..STEPS {
                    let (Some(a), Some(b)) = (end(k), end(k + 1)) else { continue };
                    strip(land, a, b, &mut out);
                }
            }
        }
    }
    out
}
type End = (Vec3, Vec3, f32);
fn strip(land: &Land, a: End, b: End, out: &mut Shape) {
    let at = |e: &End, far: f32| e.0 + e.1 * far;
    let white = outside(ink(0xFFF8EC), land.outside(a.0));
    let ink = |by: f32| alpha(white, by);
    // Seen from the sea the edge runs from b to a.
    let mut band = |a0: f32, b0: f32, a1: f32, b1: f32, c0: f32, c1: f32| {
        let p = [at(&a, a0), at(&a, a1), at(&b, b1), at(&b, b0)];
        let c = [ink(c0), ink(c1), ink(c1), ink(c0)];
        if (p[2] - p[0]).cross(p[3] - p[1]).y > 0.0 {
            out.quad_of(p, c);
        } else {
            out.quad_of([p[3], p[2], p[1], p[0]], [c[3], c[2], c[1], c[0]]);
        }
    };
    band(-0.10, -0.10, 0.05, 0.05, 0.35, 0.95);
    band(0.05, 0.05, a.2, b.2, 0.95, 0.0);
    // A second, thinner line further out: the wave that is on its way.
    let (c, d) = (a.2 + 0.22, b.2 + 0.22);
    band(c, d, c + 0.07, d + 0.07, 0.0, 0.42);
    band(c + 0.07, d + 0.07, c + 0.2, d + 0.2, 0.42, 0.0);
}
