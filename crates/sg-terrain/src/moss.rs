//! The wet ground of the Brine: a dark glossy film with a light seam, knobs that push through it, and small lights. It spreads and
//! dries up softly.

use crate::ground::Points;
use crate::land::{CHUNK, Land, SIDE};
use crate::look::{blend, cloud, hash, outside, smooth};
use bevy::math::Vec3;
use sg_shape::{Shape, alpha, ink, shade};
use sg_view::TILE;

/// How wet each tile is drawn, 0 to 1.
#[derive(Default)]
pub struct Wet {
    pub wide: i32,
    pub high: i32,
    pub now: Vec<f32>,
}
impl Wet {
    fn tile(&self, x: i32, z: i32) -> f32 {
        if x < 0 || z < 0 || x >= self.wide || z >= self.high {
            return 0.0;
        }
        self.now.get((z * self.wide + x) as usize).copied().unwrap_or(0.0)
    }
    /// Is there anything here or next to it?
    fn near(&self, x: i32, z: i32) -> bool {
        (-1..=1).any(|b| (-1..=1).any(|a| self.tile(x + a, z + b) > 0.0))
    }
    /// 0 to 1, soft between the tiles and with a ragged edge.
    fn at(&self, p: Vec3) -> f32 {
        let (x, z) = (p.x / TILE - 0.5, p.z / TILE - 0.5);
        let (x0, z0) = (x.floor(), z.floor());
        let (a, b) = (x - x0, z - z0);
        let t = |i: i32, j: i32| self.tile(x0 as i32 + i, z0 as i32 + j);
        let v = (t(0, 0) * (1.0 - a) + t(1, 0) * a) * (1.0 - b) + (t(0, 1) * (1.0 - a) + t(1, 1) * a) * b;
        let ragged = 0.7 * cloud(p.x, p.z, 0.75, 71) + 0.3 * cloud(p.x, p.z, 1.9, 72) - 0.5;
        smooth(0.28, 0.62, v + 0.42 * ragged)
    }
}

#[derive(Default)]
pub struct Moss {
    pub film: Shape,
    pub knobs: Shape,
    pub buds: Shape,
}

/// The film of the chunk that begins at tile `x0`, `z0`, on the points of its ground.
pub fn build(land: &Land, wet: &Wet, x0: i32, z0: i32, ground: &[Points]) -> Moss {
    let mut out = Moss::default();
    for (nr, points) in ground.iter().enumerate() {
        let (x, z) = (x0 + nr as i32 % CHUNK, z0 + nr as i32 / CHUNK);
        if !wet.near(x, z) || land.at(x, z).rock() {
            continue;
        }
        film(land, wet, points, &mut out.film);
        things(land, wet, x, z, &mut out);
    }
    out
}
fn film(land: &Land, wet: &Wet, points: &Points, out: &mut Shape) {
    let grown = points.map(|p| wet.at(p));
    if grown.iter().all(|w| *w <= 0.0) {
        return;
    }
    let first = out.places.len() as u32;
    for (p, w) in points.iter().zip(grown) {
        let (spot, fine) = (cloud(p.x, p.z, 0.30, 73), cloud(p.x, p.z, 1.6, 74));
        let mut c = blend(ink(0x2C1F52), ink(0x15454F), smooth(0.35, 0.8, 0.7 * spot + 0.3 * fine));
        // Pools stand in it, as clear as a mirror.
        let pool = smooth(0.70, 0.78, 0.8 * cloud(p.x, p.z, 0.42, 75) + 0.2 * fine);
        c = blend(c, ink(0x2A8288), 0.7 * pool);
        c = shade(c, 0.75 + 0.5 * fine);
        // The seam: where it is thin it is light.
        c = blend(c, ink(0x49D6C0), 0.75 * smooth(0.02, 0.4, w) * (1.0 - smooth(0.4, 0.9, w)));
        c = alpha(outside(c, land.outside(*p)), 0.93 * w);
        out.places.push((*p + Vec3::Y * (0.015 + 0.05 * w)).into());
        // Swollen: the light runs over it in small spots.
        let lean = |a: f32, b: f32| (cloud(p.x - a, p.z - b, 0.9, 76) - cloud(p.x + a, p.z + b, 0.9, 76)) * 0.35 * (1.0 - pool);
        out.normals.push(Vec3::new(lean(0.4, 0.0), 1.0, lean(0.0, 0.4)).normalize_or(Vec3::Y).into());
        out.colours.push(c);
    }
    for j in 0..SIDE - 1 {
        for i in 0..SIDE - 1 {
            let n = j * SIDE + i;
            let c = [n, n + SIDE, n + SIDE + 1, n + 1];
            if c.iter().any(|k| grown[*k] > 0.0) {
                out.corners.extend([c[0], c[1], c[2], c[0], c[2], c[3]].map(|k| first + k as u32));
            }
        }
    }
}
fn things(land: &Land, wet: &Wet, x: i32, z: i32, out: &mut Moss) {
    if land.at(x, z).cell.blocked {
        return;
    }
    for nr in 0..5 {
        let r = |k: i32| hash(x, 80 + nr * 8 + k, z);
        let (px, pz) = ((x as f32 + 0.1 + 0.8 * r(0)) * TILE, (z as f32 + 0.1 + 0.8 * r(1)) * TILE);
        let grown = wet.at(Vec3::new(px, 0.0, pz));
        // They stand in groups.
        if grown < 0.35 || cloud(px, pz, 0.28, 77) < 0.42 + 0.2 * r(7) {
            continue;
        }
        let p = Vec3::new(px, land.height(px, pz) + 0.03, pz);
        let big = smooth(0.35, 1.0, grown) * (0.8 + 1.0 * r(2));
        if nr < 2 && r(3) < 0.55 {
            // A light on a short stalk.
            let top = p + Vec3::new(r(4) - 0.5, 0.0, r(5) - 0.5) * 0.12 + Vec3::Y * 0.17 * big;
            let c = if r(6) < 0.75 { ink(0x5FF2DE) } else { ink(0xFF8FA0) };
            out.knobs.taper(p - Vec3::Y * 0.04, top, 0.045 * big, 0.025 * big, 4, ink(0x3A2C66));
            out.buds.ball(top + Vec3::Y * 0.03, Vec3::splat(0.062 * big), 5, c);
        } else if nr >= 2 && r(3) < 0.5 {
            let r0 = 0.17 * big;
            let c = blend(ink(0x3B2A6B), ink(0x1C6A6C), r(4));
            out.knobs.ball(p, Vec3::new(r0, r0 * 0.62, r0), 6, shade(c, 0.9 + 0.5 * r(5)));
        }
    }
}
