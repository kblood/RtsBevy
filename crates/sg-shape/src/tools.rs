//! Richer pieces and finishing touches: chamfered blocks, turned shapes, tubes; soft normals, painted shade, grain.

use crate::{Ink, Shape, shade};
use glam::{Mat3, Quat, Vec3};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// Between two colours.
pub fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
/// The colour with another alpha.
pub fn alpha(c: Ink, a: f32) -> Ink {
    [c[0], c[1], c[2], a]
}
/// 0 to 1, always the same for the same two numbers. For grain and small differences, not for the rules.
pub fn chance(seed: u32, nr: u32) -> f32 {
    let mut n = seed.wrapping_mul(0x9E37_79B1) ^ nr.wrapping_mul(0x85EB_CA77).wrapping_add(0x5BD1_E995);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) >> 8) as f32 / 16_777_216.0
}

impl Shape {
    /// A quad whose front looks the way of `out`, whatever the order of its corners round the rim.
    pub fn quad_out(&mut self, mut p: [Vec3; 4], out: Vec3, c: Ink) {
        if (p[2] - p[0]).cross(p[3] - p[1]).dot(out) < 0.0 {
            p.reverse();
        }
        self.quad(p, c);
    }
    pub fn tri_out(&mut self, mut p: [Vec3; 3], out: Vec3, c: Ink) {
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(out) < 0.0 {
            p.swap(1, 2);
        }
        self.tri(p, c);
    }
    /// A box with its edges cut off; the cuts are a little lighter, as if worn, which reads well from above.
    pub fn block(&mut self, middle: Vec3, half: Vec3, bevel: f32, turn: Quat, c: Ink) {
        let b = bevel.min(half.min_element() * 0.95);
        let inner = half - Vec3::splat(b);
        // The corner with these signs on the face across `axis`.
        let at = |s: [f32; 3], axis: usize| {
            let mut p = Vec3::from(s) * inner;
            p[axis] = s[axis] * half[axis];
            middle + turn * p
        };
        let (edge, low) = (shade(c, 1.28), shade(c, 0.8));
        let signs = [-1.0f32, 1.0];
        for a in 0..3 {
            let (u, v) = ((a + 1) % 3, (a + 2) % 3);
            for sa in signs {
                let s = |su: f32, sv: f32| {
                    let mut s = [0.0; 3];
                    (s[a], s[u], s[v]) = (sa, su, sv);
                    s
                };
                let mut out = Vec3::ZERO;
                out[a] = sa;
                self.quad_out([at(s(-1.0, -1.0), a), at(s(1.0, -1.0), a), at(s(1.0, 1.0), a), at(s(-1.0, 1.0), a)], turn * out, c);
                for su in signs {
                    out[u] = su;
                    let paint = if (turn * out).y > 0.1 { edge } else { low };
                    self.quad_out([at(s(su, -1.0), a), at(s(su, 1.0), a), at(s(su, 1.0), u), at(s(su, -1.0), u)], turn * out, paint);
                }
            }
        }
        for x in signs {
            for y in signs {
                for z in signs {
                    let s = [x, y, z];
                    self.tri_out([at(s, 0), at(s, 1), at(s, 2)], turn * Vec3::from(s), if y > 0.0 { edge } else { low });
                }
            }
        }
    }
    /// Turned on a lathe: rings of radius and height from bottom to top, with a colour for each band (the last one goes on).
    /// Open ends; let the profile begin and end at radius 0 to close it.
    pub fn lathe(&mut self, base: Vec3, rings: &[(f32, f32)], sides: u32, bands: &[Ink]) {
        let at = |(r, y): (f32, f32), i: u32| {
            let a = i as f32 / sides as f32 * TAU;
            base + Vec3::new(a.sin() * r, y, a.cos() * r)
        };
        for (nr, pair) in rings.windows(2).enumerate() {
            let c = bands.get(nr).or(bands.last()).copied().unwrap_or([1.0; 4]);
            for i in 0..sides {
                self.quad([at(pair[0], i), at(pair[0], i + 1), at(pair[1], i + 1), at(pair[1], i)], c);
            }
        }
    }
    /// A flat round plate that looks up, from the inner to the outer colour.
    pub fn plate(&mut self, middle: Vec3, r: f32, sides: u32, inner: Ink, outer: Ink) {
        let at = |i: u32| {
            let a = i as f32 / sides as f32 * TAU;
            middle + Vec3::new(a.sin() * r, 0.0, a.cos() * r)
        };
        for i in 0..sides {
            self.tri([middle, at(i), at(i + 1)], inner);
            let n = self.colours.len();
            self.colours[n - 2] = outer;
            self.colours[n - 1] = outer;
        }
    }
    /// A flat ring that looks up.
    pub fn ring(&mut self, middle: Vec3, r0: f32, r1: f32, sides: u32, c0: Ink, c1: Ink) {
        let at = |i: u32, r: f32| {
            let a = i as f32 / sides as f32 * TAU;
            middle + Vec3::new(a.sin() * r, 0.0, a.cos() * r)
        };
        for i in 0..sides {
            self.quad_of([at(i, r0), at(i, r1), at(i + 1, r1), at(i + 1, r0)], [c0, c1, c1, c0]);
        }
    }
    /// A closed or open pipe along points: ropes, roots, horns, hoops.
    pub fn tube(&mut self, points: &[Vec3], r0: f32, r1: f32, sides: u32, c: Ink) {
        let last = points.len().saturating_sub(1).max(1) as f32;
        let r = |i: usize| r0 + (r1 - r0) * i as f32 / last;
        for (i, p) in points.windows(2).enumerate() {
            self.taper(p[0], p[1], r(i), r(i + 1), sides, c);
        }
    }
    /// Puts every corner somewhere else and finds the normals again: bent planks, lumpy heaps, sagging cloth.
    pub fn bend(&mut self, to: impl Fn(Vec3) -> Vec3) {
        for p in &mut self.places {
            *p = to(Vec3::from(*p)).into();
        }
        let mut sums = vec![Vec3::ZERO; self.places.len()];
        for t in self.corners.chunks_exact(3) {
            let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
            let p = |i: usize| Vec3::from(self.places[i]);
            let n = (p(b) - p(a)).cross(p(c) - p(a));
            for i in [a, b, c] {
                sums[i] += n;
            }
        }
        for (n, sum) in self.normals.iter_mut().zip(sums) {
            *n = sum.normalize_or(Vec3::Y).into();
        }
    }
    /// Turned, stretched and moved, with normals to match.
    pub fn put(&mut self, o: &Shape, at: Vec3, turn: Quat, scale: Vec3) {
        let first = self.places.len() as u32;
        let flat = Mat3::from_quat(turn) * Mat3::from_diagonal(scale.recip());
        self.places.extend(o.places.iter().map(|p| <[f32; 3]>::from(at + turn * (Vec3::from(*p) * scale))));
        self.normals.extend(o.normals.iter().map(|n| <[f32; 3]>::from((flat * Vec3::from(*n)).normalize_or(Vec3::Y))));
        self.colours.extend(&o.colours);
        self.corners.extend(o.corners.iter().map(|i| i + first));
    }
    /// Rounds the light over neighbouring faces that meet flatter than `degrees`; sharper edges stay sharp.
    pub fn soft(&mut self, degrees: f32) {
        let limit = degrees.to_radians().cos();
        let key = |p: &[f32; 3]| p.map(|v| (v * 2000.0).round() as i32);
        let mut same: BTreeMap<[i32; 3], Vec<usize>> = BTreeMap::new();
        for (i, p) in self.places.iter().enumerate() {
            same.entry(key(p)).or_default().push(i);
        }
        let old: Vec<Vec3> = self.normals.iter().map(|n| Vec3::from(*n)).collect();
        for group in same.values() {
            for &i in group {
                let sum: Vec3 = group.iter().map(|&j| old[j]).filter(|n| n.dot(old[i]) >= limit).sum();
                self.normals[i] = sum.normalize_or(old[i]).into();
            }
        }
    }
    /// Painted shade: colours times `dark` at height `low`, full from `high` on.
    pub fn dusk(&mut self, low: f32, high: f32, dark: f32) {
        for (p, c) in self.places.iter().zip(&mut self.colours) {
            let t = ((p[1] - low) / (high - low).max(0.001)).clamp(0.0, 1.0);
            *c = shade(*c, dark + (1.0 - dark) * t);
        }
    }
    /// Every face a little lighter or darker, by at most `by`: 0.1 is a tenth.
    pub fn grain(&mut self, seed: u32, by: f32) {
        let mut done = vec![false; self.colours.len()];
        for t in self.corners.chunks_exact(3) {
            let light = 1.0 + (chance(seed, t[0]) * 2.0 - 1.0) * by;
            for &i in t {
                if !std::mem::replace(&mut done[i as usize], true) {
                    self.colours[i as usize] = shade(self.colours[i as usize], light);
                }
            }
        }
    }
    pub fn tint(&mut self, by: Ink) {
        for c in &mut self.colours {
            *c = std::array::from_fn(|i| c[i] * by[i]);
        }
    }
    /// All of one colour.
    pub fn paint(&mut self, all: Ink) {
        self.colours.fill(all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rich_pieces_look_outwards() {
        let mut s = Shape::default();
        s.block(Vec3::ZERO, Vec3::new(1.0, 0.6, 0.8), 0.1, Quat::from_rotation_y(0.4), [1.0; 4]);
        s.lathe(Vec3::ZERO, &[(0.0, -1.0), (1.0, -0.4), (0.7, 0.9), (0.0, 1.0)], 8, &[[1.0; 4]]);
        s.plate(Vec3::Y, 1.0, 6, [1.0; 4], [1.0; 4]);
        s.ring(Vec3::Y, 0.4, 1.0, 6, [1.0; 4], [1.0; 4]);
        s.soft(40.0);
        for t in s.corners.chunks_exact(3) {
            let p: Vec<Vec3> = t.iter().map(|i| Vec3::from(s.places[*i as usize])).collect();
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(n.length() < 1e-6 || n.dot(p[0] + p[1] + p[2]) > 0.0, "{p:?}");
            assert!(n.length() < 1e-6 || n.dot(Vec3::from(s.normals[t[0] as usize])) > 0.0);
        }
    }
}
