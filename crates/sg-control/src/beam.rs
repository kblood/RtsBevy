//! From a dot of the screen to a place in the world and back. Plain arithmetic, no physics.

use bevy::prelude::*;
use sg_contract::Map;
use sg_view::{BASIN, STEP, height, pos_at};

/// How the camera looked when this frame's picture was made up.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Lens {
    pub eye: Vec3,
    pub turn: Quat,
    /// The angle of the height of the picture.
    pub fov: f32,
    /// Dots.
    pub size: Vec2,
}
impl Default for Lens {
    fn default() -> Self {
        Lens { eye: Vec3::Y * 20.0, turn: Quat::from_rotation_x(-1.0), fov: 0.75, size: Vec2::ZERO }
    }
}
impl Lens {
    /// `dot` from the top left.
    pub fn beam(&self, dot: Vec2) -> Option<Beam> {
        if self.size.min_element() <= 0.0 {
            return None;
        }
        let k = (self.fov * 0.5).tan();
        let x = (dot.x / self.size.x * 2.0 - 1.0) * k * self.size.x / self.size.y;
        let y = (1.0 - dot.y / self.size.y * 2.0) * k;
        Some(Beam { from: self.eye, along: (self.turn * Vec3::new(x, y, -1.0)).normalize() })
    }
    /// The dot on which a place is seen; it may lie outside the picture. `None` behind the camera.
    pub fn dot(&self, at: Vec3) -> Option<Vec2> {
        let p = self.turn.inverse() * (at - self.eye);
        if p.z > -0.1 || self.size.min_element() <= 0.0 {
            return None;
        }
        let k = self.size.y * 0.5 / (self.fov * 0.5).tan() / -p.z;
        Some(Vec2::new(self.size.x * 0.5 + p.x * k, self.size.y * 0.5 - p.y * k))
    }
    /// Metres that one dot covers at this distance.
    pub fn metres(&self, far: f32) -> f32 {
        2.0 * far * (self.fov * 0.5).tan() / self.size.y.max(1.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: Vec3,
    /// Length 1.
    pub along: Vec3,
}
impl Beam {
    pub fn at(&self, far: f32) -> Vec3 {
        self.from + self.along * far
    }
    /// Where it comes down to this height.
    pub fn at_height(&self, y: f32) -> Option<Vec3> {
        let t = (y - self.from.y) / self.along.y;
        (self.along.y.abs() > 1e-4 && t > 0.0).then(|| self.at(t))
    }
    /// The first ground it meets: floors, ramps and the sides of cliffs. Beside the map the ground lies at height 0.
    pub fn ground(&self, map: &Map) -> Option<Vec3> {
        self.meet(|p| height(map, pos_at(p)), 3.0 * STEP + 0.5, -2.0 * BASIN - 0.5)
    }
    /// Walks down from `top` until it is under `high`, then halves the last step.
    fn meet(&self, high: impl Fn(Vec3) -> f32, top: f32, bottom: f32) -> Option<Vec3> {
        const PACE: f32 = 0.3;
        if self.along.y >= -0.02 {
            return None;
        }
        let start = ((top - self.from.y) / self.along.y).max(0.0);
        let end = (bottom - self.from.y) / self.along.y;
        let under = |t: f32| {
            let p = self.at(t);
            p.y <= high(p)
        };
        let mut t = start;
        while t < end {
            let next = t + PACE;
            if under(next) {
                let (mut above, mut below) = (t, next);
                for _ in 0..8 {
                    let mid = (above + below) * 0.5;
                    if under(mid) { below = mid } else { above = mid }
                }
                return Some(self.at(below));
            }
            t = next;
        }
        Some(self.at(end))
    }
    /// How near it passes to a line going up from `feet`, and how far along the beam that is.
    pub fn passes(&self, feet: Vec3, high: f32) -> (f32, f32) {
        // Nearest points of two lines, the second one with ends.
        let w = self.from - feet;
        let (b, d, e) = (self.along.y, self.along.dot(w), w.y);
        let flat = 1.0 - b * b;
        let up = if flat < 1e-5 { 0.0 } else { ((e - b * d) / flat).clamp(0.0, high) };
        let on = feet + Vec3::Y * up;
        let t = self.along.dot(on - self.from).max(0.0);
        (self.at(t).distance(on), t)
    }
    /// How far along it enters a box, if it does.
    pub fn enters(&self, low: Vec3, high: Vec3) -> Option<f32> {
        let safe = |v: f32| if v.abs() < 1e-6 { 1e-6 } else { v };
        let way = Vec3::new(safe(self.along.x), safe(self.along.y), safe(self.along.z));
        let (a, b) = ((low - self.from) / way, (high - self.from) / way);
        let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
        (near <= far && far > 0.0).then_some(near.max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dot_is_a_place_and_back() {
        let turn = Quat::from_rotation_x(-0.9);
        let lens = Lens { eye: Vec3::new(5.0, 20.0, 30.0), turn, fov: 0.75, size: Vec2::new(1600.0, 900.0) };
        let dot = Vec2::new(300.0, 700.0);
        let beam = lens.beam(dot).unwrap();
        assert!(lens.dot(beam.at(25.0)).unwrap().distance(dot) < 0.1);
        assert!(lens.dot(lens.eye - beam.along).is_none());
        // A cliff of two metres for all that is south of z = 10.
        let high = |p: Vec3| if p.z > 10.0 { 2.0 } else { 0.0 };
        let hit = lens.beam(Vec2::new(800.0, 450.0)).unwrap().meet(high, 8.0, -2.0).unwrap();
        assert!((hit.y - high(hit)).abs() < 0.05, "{hit}");
        assert!(beam.enters(beam.at(9.0), beam.at(12.0)).is_some());
        assert!(beam.passes(beam.at(10.0) - Vec3::Y, 2.0).0 < 0.01);
    }
}
