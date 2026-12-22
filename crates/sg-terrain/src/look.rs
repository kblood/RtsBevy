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
    let (x, z) = (x * by, z * by);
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
    pub ramp: bool,
    /// Metres to the nearest water, higher wall, edge above a cliff; 9 for far.
    pub water: f32,
    pub wall: f32,
    pub edge: f32,
    /// Metres outside of the map.
    pub outside: f32,
}

pub fn sand(p: Vec3, at: &Place) -> Ink {
    let (wide, mid, fine) = (cloud(p.x, p.z, 0.085, 1), cloud(p.x, p.z, 0.31, 2), cloud(p.x, p.z, 1.3, 3));
    let (low, high, grass) = match at.level {
        0 => (ink(0xB98F5E), ink(0xD9B47E), ink(0x9A9A5C)),
        1 => (ink(0xCBA878), ink(0xEBCF9E), ink(0xA5A867)),
        _ => (ink(0xD2BC97), ink(0xF3E3C2), ink(0x93A56E)),
    };
    let mut c = blend(low, high, 0.15 + 0.55 * wide + 0.35 * mid);
    // Salt grass grows where the ground lies dry, more of it higher up.
    let grown = [0.70, 0.60, 0.50][usize::from(at.level).min(2)];
    c = blend(c, grass, 0.75 * smooth(grown, grown + 0.14, 0.7 * wide + 0.3 * mid + 0.12 * (fine - 0.5)));
    // Pale crusts of salt in hollows.
    c = blend(c, ink(0xF4E6DC), 0.55 * smooth(0.74, 0.88, cloud(p.x, p.z, 0.21, 4) * 0.8 + fine * 0.2));
    if at.ramp {
        c = blend(c, ink(0xCFA56C), 0.65 + 0.25 * mid);
    }
    // The tide leaves a dark hem along the shore.
    c = blend(c, ink(0x86643F), 0.8 * (1.0 - smooth(0.3, 2.6 + 1.2 * mid, at.water)));
    finish(c, 0.92 + 0.16 * fine, p, at)
}
/// The floor of a basin: ripples of wet sand.
pub fn ripples(p: Vec3, at: &Place, pool: f32) -> Ink {
    let (wide, fine) = (cloud(p.x, p.z, 0.12, 5), cloud(p.x, p.z, 1.1, 6));
    let wave = (p.x * 1.15 + p.z * 2.2 + 5.0 * wide + 1.2 * fine).sin() * 0.5 + 0.5;
    let mut c = blend(ink(0x7C6248), ink(0xB4936B), 0.15 + 0.5 * wide + 0.35 * wave);
    c = blend(c, ink(0x4E6E62), 0.55 * smooth(0.55, 0.75, cloud(p.x, p.z, 0.27, 7)));
    c = blend(c, ink(0x3F5A58), 0.8 * pool);
    c = blend(c, ink(0x6B5038), 0.5 * (1.0 - smooth(0.0, 1.2, at.edge)));
    finish(c, 0.93 + 0.14 * fine, p, at)
}
pub fn seabed(p: Vec3, at: &Place) -> Ink {
    let c = blend(ink(0x2F5257), ink(0x5E7A6C), cloud(p.x, p.z, 0.3, 8));
    finish(c, 1.0, p, at)
}
pub fn rock(p: Vec3, up: f32, at: &Place) -> Ink {
    let c = blend(chalk((p.y / BED).floor() as i32), ink(0xE9E0CE), 0.35 + 0.5 * smooth(0.5, 0.95, up));
    let mossy = 0.6 * smooth(0.6, 0.72, cloud(p.x, p.z, 0.4, 9)) * smooth(0.6, 0.9, up);
    finish(blend(c, ink(0x8C9A6A), mossy), 0.80 + 0.30 * cloud(p.x, p.z, 0.9, 10), p, at)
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
