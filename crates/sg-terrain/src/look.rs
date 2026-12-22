//! Chance, noise, colours. No engine in here.

use bevy::math::Vec3;
use sg_shape::{Ink, ink, mix, shade};

/// 0 to 1, always the same for the same three numbers: nothing jumps when a chunk is built again.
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
/// [`mix`] that stays between the two.
pub fn blend(a: Ink, b: Ink, t: f32) -> Ink {
    mix(a, b, t.clamp(0.0, 1.0))
}
/// Soft spots, one metre wide at `by` 1. 0 to 1, mostly in the middle.
pub fn cloud(x: f32, z: f32, by: f32, seed: i32) -> f32 {
    // Turned, or one would see that the spots lie on a square net.
    let (x, z) = ((x * 0.80 - z * 0.60) * by, (x * 0.60 + z * 0.80) * by);
    let (x0, z0) = (x.floor(), z.floor());
    let (a, b) = (smooth(0.0, 1.0, x - x0), smooth(0.0, 1.0, z - z0));
    let at = |i: i32, j: i32| hash(x0 as i32 + i, seed, z0 as i32 + j);
    let near = at(0, 0) + (at(1, 0) - at(0, 0)) * a;
    let far = at(0, 1) + (at(1, 1) - at(0, 1)) * a;
    near + (far - near) * b
}

/// Beds of chalk from below upwards; they lie at the same height everywhere, so that cliffs read as layers.
const BEDS: [u32; 7] = [0x9C7C62, 0xD8C4A2, 0xB98F70, 0xEADFC8, 0xC9A588, 0xF1EADB, 0xD6B79A];
/// Height of a bed in metres.
pub const BED: f32 = 0.4;

pub fn chalk(bed: i32) -> Ink {
    ink(BEDS[bed.rem_euclid(BEDS.len() as i32) as usize])
}
/// How far a bed stands out of the wall.
pub fn ledge(bed: i32) -> f32 {
    [0.10, 0.20, 0.04, 0.17, 0.02, 0.13, 0.06][bed.rem_euclid(7) as usize]
}

/// What the painter of the ground knows of a place.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub level: u8,
    /// The same as a number that grows evenly over a ramp.
    pub high: f32,
    /// How much it is painted as a trodden way: most on a ramp, less beside it.
    pub ramp: f32,
    /// Metres to the nearest water, higher wall, edge above a cliff; 9 for far.
    pub water: f32,
    pub wall: f32,
    pub edge: f32,
    /// Metres outside of the map.
    pub outside: f32,
}

pub fn sand(p: Vec3, at: &Place) -> Ink {
    let (wide, mid, fine) = (cloud(p.x, p.z, 0.085, 1), cloud(p.x, p.z, 0.31, 2), cloud(p.x, p.z, 1.3, 3));
    // Paler and greyer than real sand: orange machines, red shells and gold must stand out from it. Lighter with each level.
    let inks = [
        [ink(0x9C8870), ink(0xBFAA8E), ink(0x7F8A62)],
        [ink(0xBCAB94), ink(0xDCCDB6), ink(0x92A072)],
        [ink(0xCCC2B0), ink(0xECE4D4), ink(0x88A07A)],
    ];
    let under = (at.high.max(0.0) as usize).min(1);
    let part = (at.high - under as f32).clamp(0.0, 1.0);
    let [low, high, grass] = [0, 1, 2].map(|n| blend(inks[under][n], inks[under + 1][n], part));
    let mut c = blend(low, high, 0.15 + 0.55 * wide + 0.35 * mid);
    // Salt grass grows where the ground lies dry, more of it higher up.
    c = blend(c, grass, 0.75 * grown(p.x, p.z, at.level));
    // Pale crusts of salt in hollows.
    c = blend(c, ink(0xF4E6DC), 0.55 * smooth(0.74, 0.88, cloud(p.x, p.z, 0.21, 4) * 0.8 + fine * 0.2));
    // Trodden and rolled flat.
    let track = smooth(0.35, 0.75, cloud(p.x, p.z, 0.36, 19));
    c = blend(c, blend(ink(0xAC8A64), ink(0xCDAE86), track), at.ramp * (0.62 + 0.25 * mid));
    // The tide leaves a dark hem along the shore.
    c = blend(c, ink(0x6E5C4A), 0.8 * (1.0 - smooth(0.3, 2.6 + 1.2 * mid, at.water)));
    finish(c, 0.92 + 0.16 * fine, p, at)
}
/// How thick the salt grass grows, 0 to 1.
pub fn grown(x: f32, z: f32, level: u8) -> f32 {
    let from = [0.66, 0.59, 0.52][usize::from(level).min(2)];
    let v = 0.65 * cloud(x, z, 0.085, 1) + 0.35 * cloud(x, z, 0.31, 2) + 0.14 * (cloud(x, z, 1.3, 3) - 0.5);
    smooth(from, from + 0.12, v)
}
/// The floor of a basin: ripples of wet sand.
pub fn ripples(p: Vec3, at: &Place, pool: f32) -> Ink {
    let (wide, fine) = (cloud(p.x, p.z, 0.12, 5), cloud(p.x, p.z, 1.1, 6));
    let wave = (p.x * 1.15 + p.z * 2.2 + 5.0 * wide + 1.2 * fine).sin() * 0.5 + 0.5;
    let mut c = blend(ink(0x665E58), ink(0x978A7C), 0.15 + 0.5 * wide + 0.35 * wave);
    c = blend(c, ink(0x4E6E62), 0.55 * smooth(0.52, 0.80, 0.7 * cloud(p.x, p.z, 0.24, 7) + 0.3 * cloud(p.x, p.z, 0.8, 20)));
    c = blend(c, ink(0x3F5A58), 0.8 * pool);
    c = blend(c, ink(0x54483F), 0.6 * (1.0 - smooth(0.0, 1.2, at.edge)));
    under_water(c, 0.93 + 0.14 * fine, p, at)
}
pub fn seabed(p: Vec3, at: &Place) -> Ink {
    let c = blend(ink(0x2F5257), ink(0x5E7A6C), cloud(p.x, p.z, 0.3, 8));
    under_water(c, 1.0, p, at)
}
/// Its edge is a bank that goes up, not a lip in the light.
fn under_water(c: Ink, by: f32, p: Vec3, at: &Place) -> Ink {
    finish(c, by, p, &Place { edge: 9.0, ..*at })
}
pub fn rock(p: Vec3, up: f32, at: &Place) -> Ink {
    let c = blend(chalk((p.y / BED).floor() as i32), ink(0xB4A8A2), 0.62 + 0.28 * smooth(0.5, 0.95, up));
    let mossy = 0.6 * smooth(0.6, 0.72, cloud(p.x, p.z, 0.4, 9)) * smooth(0.6, 0.9, up);
    finish(blend(c, ink(0x7E8C66), mossy), 0.76 + 0.24 * cloud(p.x, p.z, 0.9, 10), p, at)
}
/// Shade at the foot of walls, light on the lip of a cliff, night outside the map.
fn finish(c: Ink, by: f32, p: Vec3, at: &Place) -> Ink {
    let foot = 0.62 + 0.38 * smooth(-0.1, 1.3, at.wall);
    let lip = 0.45 * (1.0 - smooth(0.1, 0.9 + 0.3 * hash((p.x * 2.0) as i32, 3, (p.z * 2.0) as i32), at.edge));
    let c = blend(shade(c, by * foot), ink(0xFFF6E6), lip);
    outside(c, at.outside)
}
pub fn outside(c: Ink, metres: f32) -> Ink {
    let night = [0.012, 0.018, 0.034, c[3]];
    blend(c, night, 0.35 * smooth(0.0, 1.0, metres) + 0.65 * smooth(1.0, 26.0, metres))
}

/// How deep the rare pools of a basin are at a place, 0 to 1: they keep their water at low tide.
pub fn pool(x: f32, z: f32) -> f32 {
    smooth(0.71, 0.80, 0.8 * cloud(x, z, 0.23, 11) + 0.2 * cloud(x, z, 0.9, 12))
}
