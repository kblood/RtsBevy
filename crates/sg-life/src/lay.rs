//! Where animals and landmarks belong. It is read from the map alone, by a hash of its cells: the same map always looks the same, on every
//! machine, and the simulation knows nothing of it. No engine in here.

use bevy::math::{Vec2, Vec3};
use sg_contract::{Cell, Ground, Map, Tile};
use sg_view::{STEP, TILE};

/// 0 to 1, always the same for the same three numbers.
pub fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ (z as u32).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}
pub fn smooth(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn cloud(x: f32, z: f32, by: f32, seed: i32) -> f32 {
    // Turned as in `sg-terrain`.
    let (x, z) = ((x * 0.80 - z * 0.60) * by, (x * 0.60 + z * 0.80) * by);
    let (x0, z0) = (x.floor(), z.floor());
    let (a, b) = (smooth(0.0, 1.0, x - x0), smooth(0.0, 1.0, z - z0));
    let at = |i: i32, j: i32| hash(x0 as i32 + i, seed, z0 as i32 + j);
    let near = at(0, 0) + (at(1, 0) - at(0, 0)) * a;
    let far = at(0, 1) + (at(1, 1) - at(0, 1)) * a;
    near + (far - near) * b
}
/// Height of the rock in the middle of a large one, as `sg-terrain` draws it (`Land::rise`). Where it differs a little, nothing gapes: the
/// landmarks go on for a metre and a half below their feet.
fn crag(x: f32, z: f32) -> f32 {
    2.7 * (0.55 + 0.75 * cloud(x, z, 0.45, 15)) + 0.35 * cloud(x, z, 1.7, 16)
}

/// Beyond the edge of the map the last tiles go on.
pub fn cell(map: &Map, x: i32, z: i32) -> Cell {
    let (wide, high) = (i32::from(map.wide), i32::from(map.high));
    map.at(x.clamp(0, (wide - 1).max(0)), z.clamp(0, (high - 1).max(0))).map(|t| map[t]).unwrap_or_default()
}
/// One number for the lie of the land.
pub fn print(map: &Map) -> i32 {
    let first = (u32::from(map.wide) << 8) | u32::from(map.high);
    map.cells.iter().fold(first, |h, c| (h ^ (c.ground as u32 * 5 + u32::from(c.level))).wrapping_mul(0x0100_0193)) as i32
}

pub struct Place {
    pub at: Vec3,
    pub yaw: f32,
}
/// Tiles beyond the edge where a landmark may stand; most of them; tiles between two; from a start: at least, and at most for the first.
const OUTSIDE: i32 = 3;
const MOST: usize = 8;
const APART: i32 = 15;
const START: (i32, i32) = (9, 27);

/// Places for landmarks: rock for two tiles all round, or outside of the map behind a rim of rock. One near each start, then all over.
pub fn landmarks(map: &Map) -> Vec<Place> {
    let salt = print(map);
    let solid = |x: i32, z: i32| {
        let level = cell(map, x, z).level;
        (-2..=2).all(|b| {
            (-2..=2).all(|a| {
                let c = cell(map, x + a, z + b);
                // The needles and ribs of the terrain have rocks of their own.
                let free = a.abs().max(b.abs()) > 1 || map.at(x + a, z + b).is_none() || c.decor == 0;
                c.ground == Ground::Rock && c.level == level && free
            })
        })
    };
    let mut all = Vec::new();
    for z in -OUTSIDE..i32::from(map.high) + OUTSIDE {
        for x in -OUTSIDE..i32::from(map.wide) + OUTSIDE {
            if solid(x, z) {
                // Rather on the map than round it, where only the edge of the picture shows them.
                let by = if map.at(x, z).is_some() { 0.3 } else { 1.0 };
                all.push((hash(x ^ salt, 71, z) * by, x, z));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let far = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs().max((a.1 - b.1).abs());
    let starts: Vec<(i32, i32)> = map.starts.iter().map(|t| (i32::from(t.x), i32::from(t.y))).collect();
    let mut taken: Vec<(i32, i32)> = Vec::new();
    let near = starts.iter().map(|s| Some(*s)).chain([None]);
    for home in near {
        for (_, x, z) in &all {
            let p = (*x, *z);
            if taken.len() == MOST {
                break;
            }
            let good = taken.iter().all(|t| far(*t, p) >= APART) && starts.iter().all(|s| far(*s, p) >= START.0);
            if good && home.is_none_or(|h| far(h, p) <= START.1) {
                taken.push(p);
                if home.is_some() {
                    break;
                }
            }
        }
    }
    let place = |(x, z): (i32, i32)| {
        let (px, pz) = ((x as f32 + 0.5) * TILE, (z as f32 + 0.5) * TILE);
        let rise =
            [(0.0, 0.0), (1.6, 0.0), (-1.6, 0.0), (0.0, 1.6), (0.0, -1.6)].iter().map(|(a, b)| crag(px + a, pz + b)).sum::<f32>() / 5.0;
        // They show their face to the south, where the camera is.
        Place { at: Vec3::new(px, f32::from(cell(map, x, z).level) * STEP + rise - 0.25, pz), yaw: (hash(x, 72, z) - 0.5) * 1.7 }
    };
    taken.into_iter().map(place).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haunt {
    /// Dry ground at the foot of rocks.
    Foot,
    /// Dry ground by the water.
    Shore,
    /// The middle of a basin.
    Pool,
}
/// Homes for animals: aside from starts, salt, ramps and narrow passes. `apart` in tiles.
pub fn homes(map: &Map, haunt: Haunt, most: usize, apart: i32) -> Vec<Tile> {
    let salt = print(map) ^ (haunt as i32 * 977);
    let good = |t: Tile| {
        let (x, z) = (i32::from(t.x), i32::from(t.y));
        let c = map[t];
        let round = |r: i32, sort: &dyn Fn(Cell) -> bool| {
            (-r..=r).flat_map(|b| (-r..=r).map(move |a| (a, b))).filter(|(a, b)| sort(cell(map, x + a, z + b))).count()
        };
        let water = |c: Cell| matches!(c.ground, Ground::Basin | Ground::Deep);
        let quiet = !c.blocked && !c.ramp && !c.keep_free && map.starts.iter().all(|s| s.x.abs_diff(t.x).max(s.y.abs_diff(t.y)) > 9);
        quiet
            && match haunt {
                Haunt::Foot => {
                    c.ground == Ground::Land && round(1, &|c| c.ground == Ground::Rock) > 1 && round(2, &|c| c.ground == Ground::Land) > 11
                }
                Haunt::Shore => c.ground == Ground::Land && round(1, &water) > 0 && round(1, &|c| c.ground == Ground::Land) > 3,
                Haunt::Pool => c.ground == Ground::Basin && round(1, &|c| c.ground == Ground::Basin) == 9,
            }
    };
    let mut all: Vec<(f32, Tile)> = map.tiles().filter(|t| good(*t)).map(|t| (hash(t.x.into(), salt, t.y.into()), t)).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut taken: Vec<Tile> = Vec::new();
    for (_, t) in all {
        if taken.len() == most {
            break;
        }
        if taken.iter().all(|o| i32::from(o.x.abs_diff(t.x).max(o.y.abs_diff(t.y))) >= apart) {
            taken.push(t);
        }
    }
    taken
}

/// May an animal of this ground and level stand there?
pub fn free(map: &Map, p: Vec2, ground: Ground, level: u8) -> bool {
    let (x, z) = ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32);
    map.at(x, z).is_some_and(|t| {
        let c = map[t];
        c.ground == ground && c.level == level && !c.blocked && !c.ramp
    })
}
