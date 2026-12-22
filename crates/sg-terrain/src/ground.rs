//! The shape of a chunk: sand, basins, sea bed, rocks, and the chalk walls between the levels.

use crate::land::{CHUNK, Land, SIDE, STEPS, dip};
use crate::look::{BED, blend, chalk, cloud, hash, ledge, outside, pool, ripples, rock, sand, seabed, smooth};
use bevy::math::Vec3;
use sg_contract::Ground;
use sg_shape::{Ink, Shape, ink, shade};
use sg_view::TILE;

/// The points of a tile, row by row.
pub type Points = [Vec3; SIDE * SIDE];

/// The four sides of a tile: where the neighbour is, where the edge begins (seen from the neighbour, going right), which way it goes.
/// Edge, up and outwards are a right-handed set, so quads (start, end, end up, start up) are fronts.
pub struct Side {
    pub to: (i32, i32),
    pub start: (i32, i32),
    pub along: (i32, i32),
}
pub const SIDES: [Side; 4] = [
    Side { to: (0, 1), start: (0, 1), along: (1, 0) },
    Side { to: (1, 0), start: (1, 1), along: (0, -1) },
    Side { to: (0, -1), start: (1, 0), along: (-1, 0) },
    Side { to: (-1, 0), start: (0, 0), along: (0, 1) },
];
impl Side {
    /// Point `k` of the net along this side of a tile.
    pub fn net(&self, x: i32, z: i32, k: i32) -> (i32, i32) {
        ((x + self.start.0) * STEPS + self.along.0 * k, (z + self.start.1) * STEPS + self.along.1 * k)
    }
}

/// Draws the ground of the chunk that begins at tile `x0`, `z0` and gives back its points, for what is laid over it.
pub fn build(land: &Land, x0: i32, z0: i32, out: &mut Shape) -> Vec<Points> {
    let mut all = Vec::with_capacity((CHUNK * CHUNK) as usize);
    for z in z0..z0 + CHUNK {
        for x in x0..x0 + CHUNK {
            let points: Points = std::array::from_fn(|n| {
                let (i, j) = ((n % SIDE) as i32, (n / SIDE) as i32);
                land.point(x, z, x * STEPS + i, z * STEPS + j)
            });
            top(land, x, z, &points, out);
            for side in &SIDES {
                wall(land, x, z, side, out);
            }
            all.push(points);
        }
    }
    all
}

fn top(land: &Land, x: i32, z: i32, points: &Points, out: &mut Shape) {
    let lot = land.at(x, z);
    let inks: [Ink; SIDE * SIDE] = std::array::from_fn(|n| {
        let p = points[n];
        let plain = Vec3::new((x * STEPS) as f32 + (n % SIDE) as f32, 0.0, (z * STEPS) as f32 + (n / SIDE) as f32) * (TILE / STEPS as f32)
            + Vec3::Y * p.y;
        let at = land.place(x, z, plain);
        match lot.cell.ground {
            Ground::Land => sand(p, &at),
            Ground::Basin => ripples(p, &at, pool(p.x, p.z)),
            Ground::Deep => seabed(p, &at),
            Ground::Rock => rock(p, 1.0, &at),
        }
    });
    let slope = |nr: usize, by: usize| (points[nr + by * (SIDE - 2)].y - points[nr].y) / (TILE * (SIDE - 2) as f32 / STEPS as f32);
    let ramp = if lot.cell.ramp { Vec3::new(-slope(SIDE + 1, 1), 1.0, -slope(SIDE + 1, SIDE)) } else { Vec3::Y };
    let normals: [Vec3; SIDE * SIDE] = std::array::from_fn(|n| {
        let p = points[n];
        // A slope of the sand stronger than it is: low sun shall draw it.
        let lean = |a: f32, b: f32| (dip(p.x + a, p.z + b) - dip(p.x - a, p.z - b)) * 2.5;
        (ramp + Vec3::new(lean(0.35, 0.0), 0.0, lean(0.0, 0.35))).normalize_or(Vec3::Y)
    });
    let first = out.places.len() as u32;
    let flat = |c: [usize; 4]| {
        let y = c.map(|n| points[n].y);
        let (low, high) = (y.iter().copied().fold(f32::MAX, f32::min), y.iter().copied().fold(f32::MIN, f32::max));
        !lot.rock() && (lot.cell.ramp || high - low < 0.25)
    };
    let mut kept = false;
    for j in 0..SIDE - 1 {
        for i in 0..SIDE - 1 {
            let n = j * SIDE + i;
            // Counter-clockwise from above: north-west, south-west, south-east, north-east.
            let c = [n, n + SIDE, n + SIDE + 1, n + 1];
            if flat(c) {
                if !kept {
                    kept = true;
                    out.places.extend(points.iter().map(|p| <[f32; 3]>::from(*p)));
                    out.normals.extend(normals.iter().map(|p| <[f32; 3]>::from(*p)));
                    out.colours.extend(inks);
                }
                out.corners.extend([c[0], c[1], c[2], c[0], c[2], c[3]].map(|k| first + k as u32));
            }
        }
    }
    for j in 0..SIDE - 1 {
        for i in 0..SIDE - 1 {
            let n = j * SIDE + i;
            let c = [n, n + SIDE, n + SIDE + 1, n + 1];
            if flat(c) {
                continue;
            }
            // Broken ground: faces with edges, cut along the shorter way.
            let across = (points[c[0]].y - points[c[2]].y).abs() < (points[c[1]].y - points[c[3]].y).abs();
            let faces = if across { [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] } else { [[c[0], c[1], c[3]], [c[1], c[2], c[3]]] };
            for f in faces {
                let p = f.map(|k| points[k]);
                let up = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y).y;
                let middle = (p[0] + p[1] + p[2]) / 3.0;
                let c = if lot.rock() { rock(middle, up, &land.place(x, z, middle)) } else { shade(inks[f[0]], 0.72 + 0.3 * up) };
                out.tri(p, c);
            }
        }
    }
}

/// The wall between a tile and a lower neighbour, drawn by the higher one.
fn wall(land: &Land, x: i32, z: i32, side: &Side, out: &mut Shape) {
    let (nx, nz) = (x + side.to.0, z + side.to.1);
    let ends = |k: i32| {
        let (i, j) = side.net(x, z, k);
        let (high, low) = (land.point(x, z, i, j), land.point(nx, nz, i, j));
        (i, j, high, low.y)
    };
    for k in 0..STEPS {
        let (a, b) = (ends(k), ends(k + 1));
        if a.2.y - a.3 < 0.03 && b.2.y - b.3 < 0.03 {
            continue;
        }
        let deep = (a.2.y - a.3).max(b.2.y - b.3) > 0.9;
        let ways = [land.down(a.0, a.1), land.down(b.0, b.1)];
        // Down to a little under the lower ground, which has dips of its own.
        let (bottom, crest) = (a.3.min(b.3) - 0.08, a.2.y.max(b.2.y));
        let place = |end: &(i32, i32, Vec3, f32), way: usize, y: f32, bed: i32| {
            let (top, low) = (end.2.y, end.3.min(end.2.y) - 0.08);
            let y = y.clamp(low, top);
            let free = smooth(0.0, 0.25, top - y);
            let foot = 0.42 * (1.0 - smooth(0.0, 1.1, y - low)) * smooth(0.6, 1.6, top - low);
            let out = if deep { free * (ledge(bed) + 0.16 * hash(end.0, bed, end.1) + foot) } else { free * 0.05 };
            Vec3::new(end.2.x + ways[way].x * out, y, end.2.z + ways[way].y * out)
        };
        let (from, to) = ((bottom / BED).floor() as i32, (crest / BED).ceil() as i32);
        for bed in from..to {
            let (y0, y1) = (bed as f32 * BED, (bed + 1) as f32 * BED);
            if y1 < bottom || y0 > crest {
                continue;
            }
            // Each bed ends in a small step of its own, so that light and shade draw a line between them.
            let p = [place(&a, 0, y0, bed), place(&b, 1, y0, bed), place(&b, 1, y1, bed), place(&a, 0, y1, bed)];
            if (p[2] - p[0]).cross(p[3] - p[1]).length_squared() < 1e-5 {
                continue;
            }
            let middle = (p[0] + p[2]) / 2.0;
            let grain = 0.86 + 0.24 * hash(a.0 + 7, bed, a.1 + k) + 0.10 * (cloud(middle.x + middle.z, middle.y, 0.8, 18) - 0.5);
            let foot = 0.68 + 0.32 * smooth(0.0, 1.3, middle.y - bottom);
            let c = shade(chalk(bed), grain * foot);
            let c = if land.at(nx, nz).water() { blend(ink(0x6C5A48), c, smooth(0.1, 0.5, middle.y - bottom)) } else { c };
            out.quad(p, outside(c, land.outside(middle)));
            // The top of the bed below shows where it stands out further than this one.
            let below = [place(&a, 0, y0, bed - 1), place(&b, 1, y0, bed - 1), p[1], p[0]];
            if bed > from && (below[2] - below[0]).cross(below[3] - below[1]).length_squared() > 1e-6 {
                out.quad(below, outside(shade(chalk(bed - 1), 1.08 * foot), land.outside(middle)));
            }
        }
    }
}
