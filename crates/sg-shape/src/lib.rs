//! Building meshes from simple pieces, with a colour for each corner. Engine-free: `sg_view::mesh` makes a Bevy mesh of it.
//! y is up; a front is counter-clockwise. World units: metres, a tile is 2.
//!
//! Owner: lane `props`. Used by terrain, figures, effects and control.

#![forbid(unsafe_code)]

mod tools;
pub use tools::{alpha, chance, mix};

use glam::{Quat, Vec3};

/// Linear RGBA. Alpha 1 is solid.
pub type Ink = [f32; 4];

/// A colour as in a paint program, `ink(0xE88C42)`.
pub fn ink(rgb: u32) -> Ink {
    let one = |shift: u32| {
        let c = ((rgb >> shift) & 255) as f32 / 255.0;
        if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    [one(16), one(8), one(0), 1.0]
}
/// Lighter over 1, darker under 1.
pub fn shade(c: Ink, by: f32) -> Ink {
    [c[0] * by, c[1] * by, c[2] * by, c[3]]
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub places: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colours: Vec<Ink>,
    pub corners: Vec<u32>,
}
impl Shape {
    pub fn is_empty(&self) -> bool {
        self.corners.is_empty()
    }
    pub fn tri(&mut self, p: [Vec3; 3], c: Ink) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let first = self.places.len() as u32;
        for at in p {
            self.places.push(at.into());
            self.normals.push(n.into());
            self.colours.push(c);
        }
        self.corners.extend([first, first + 1, first + 2]);
    }
    /// Four corners counter-clockwise, seen from the front.
    pub fn quad(&mut self, p: [Vec3; 4], c: Ink) {
        self.quad_of(p, [c; 4]);
    }
    /// The same with a colour for each corner.
    pub fn quad_of(&mut self, p: [Vec3; 4], c: [Ink; 4]) {
        let n = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or(Vec3::Y);
        let first = self.places.len() as u32;
        for (at, c) in p.into_iter().zip(c) {
            self.places.push(at.into());
            self.normals.push(n.into());
            self.colours.push(c);
        }
        self.corners.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    /// A box by its middle and half its size, turned by `turn`.
    pub fn cuboid(&mut self, middle: Vec3, half: Vec3, turn: Quat, c: Ink) {
        for (n, u) in [
            (Vec3::X, Vec3::Y),
            (Vec3::NEG_X, Vec3::Y),
            (Vec3::Y, Vec3::Z),
            (Vec3::NEG_Y, Vec3::Z),
            (Vec3::Z, Vec3::Y),
            (Vec3::NEG_Z, Vec3::Y),
        ] {
            let v = n.cross(u);
            let at = |a: f32, b: f32| middle + turn * ((n + u * a + v * b) * half);
            self.quad([at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)], c);
        }
    }
    /// A pillar, cone or prism round a line, `sides` corners, with lids.
    pub fn taper(&mut self, from: Vec3, to: Vec3, r0: f32, r1: f32, sides: u32, c: Ink) {
        let axis = (to - from).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, axis);
        let rim = |i: u32| {
            let a = i as f32 / sides as f32 * std::f32::consts::TAU;
            turn * Vec3::new(a.sin(), 0.0, a.cos())
        };
        for i in 0..sides {
            let (a, b) = (rim(i), rim(i + 1));
            self.quad([from + a * r0, from + b * r0, to + b * r1, to + a * r1], c);
            if r1 > 0.0 {
                self.tri([to, to + a * r1, to + b * r1], c);
            }
            if r0 > 0.0 {
                self.tri([from, from + b * r0, from + a * r0], c);
            }
        }
    }
    /// A round thing with three radii.
    pub fn ball(&mut self, middle: Vec3, r: Vec3, sides: u32, c: Ink) {
        let rings = sides.div_ceil(2).max(2);
        let at = |ring: u32, side: u32| {
            let (up, round) = (ring as f32 / rings as f32 * std::f32::consts::PI, side as f32 / sides as f32 * std::f32::consts::TAU);
            middle + Vec3::new(up.sin() * round.sin(), -up.cos(), up.sin() * round.cos()) * r
        };
        for ring in 0..rings {
            for side in 0..sides {
                self.quad([at(ring, side), at(ring, side + 1), at(ring + 1, side + 1), at(ring + 1, side)], c);
            }
        }
    }
    /// Another shape, moved, turned and scaled into this one.
    pub fn add(&mut self, o: &Shape, at: Vec3, turn: Quat, scale: f32) {
        let first = self.places.len() as u32;
        self.places.extend(o.places.iter().map(|p| <[f32; 3]>::from(at + turn * (Vec3::from(*p) * scale))));
        self.normals.extend(o.normals.iter().map(|n| <[f32; 3]>::from(turn * Vec3::from(*n))));
        self.colours.extend(&o.colours);
        self.corners.extend(o.corners.iter().map(|i| i + first));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fronts_look_outwards() {
        let mut s = Shape::default();
        s.cuboid(Vec3::ZERO, Vec3::splat(1.0), Quat::IDENTITY, [1.0; 4]);
        s.taper(Vec3::NEG_Y, Vec3::Y, 1.0, 0.5, 6, [1.0; 4]);
        s.ball(Vec3::ZERO, Vec3::splat(1.0), 8, [1.0; 4]);
        for t in s.corners.chunks_exact(3) {
            let p: Vec<Vec3> = t.iter().map(|i| Vec3::from(s.places[*i as usize])).collect();
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(n.length() < 1e-6 || n.dot(p[0] + p[1] + p[2]) > 0.0, "{p:?}");
        }
    }
}
