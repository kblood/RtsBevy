//! Flat marks on the ground: soft shadows, rings round the chosen. No engine.

use bevy::math::Vec3;
use sg_shape::{Ink, Shape, alpha};
use std::f32::consts::TAU;

/// Puts places on the ground, ramps and edges included: from x and z to y.
pub type Floor<'a> = &'a dyn Fn(Vec3) -> f32;

pub fn owner(player: u8) -> Ink {
    let c = sg_view::colour(sg_view::c::PlayerId(player)).to_linear();
    [c.red, c.green, c.blue, 1.0]
}

/// A soft dark spot under somebody who flies, or under everybody when there are no real shadows.
pub fn shadow(s: &mut Shape, at: Vec3, r: f32, dark: f32, floor: Floor) {
    const SIDES: u32 = 14;
    let down = |p: Vec3| Vec3::new(p.x, floor(p), p.z);
    let rim = |i: u32, r: f32| {
        let a = i as f32 / SIDES as f32 * TAU;
        down(at + Vec3::new(a.sin() * r, 0.0, a.cos() * r))
    };
    let (mid, half, none) = ([0.0, 0.004, 0.012, dark], [0.0, 0.004, 0.012, dark * 0.75], [0.0, 0.004, 0.012, 0.0]);
    let middle = down(at);
    for i in 0..SIDES {
        fan(s, [middle, rim(i, r * 0.6), rim(i + 1, r * 0.6)], [mid, half, half]);
        band(s, [rim(i, r * 0.6), rim(i, r), rim(i + 1, r), rim(i + 1, r * 0.6)], [half, none, none, half]);
    }
}

/// A ring with a soft inside; `strength` 0 to 1.
pub fn ring(s: &mut Shape, at: Vec3, r: f32, c: Ink, strength: f32, floor: Floor) {
    let sides = (12.0 + r * 8.0).min(40.0) as u32;
    let wide = 0.07 + r * 0.025;
    let rim = |i: u32, r: f32| {
        let a = i as f32 / sides as f32 * TAU;
        let p = at + Vec3::new(a.sin() * r, 0.0, a.cos() * r);
        Vec3::new(p.x, floor(p), p.z)
    };
    let (line, soft, none) = (alpha(c, 0.95 * strength), alpha(c, 0.3 * strength), alpha(c, 0.0));
    let dark = [0.0, 0.0, 0.0, 0.45 * strength];
    for i in 0..sides {
        let four = |a: f32, b: f32| [rim(i, a), rim(i, b), rim(i + 1, b), rim(i + 1, a)];
        band(s, four(r * 0.7, r), [none, soft, soft, none]);
        band(s, four(r - 0.025, r + wide + 0.025), [dark; 4]);
        band(s, four(r, r + wide), [line; 4]);
    }
}

/// Four corners round a building. `half` its size in metres.
pub fn corners(s: &mut Shape, at: Vec3, half: (f32, f32), c: Ink, strength: f32, floor: Floor) {
    let (line, dark) = (alpha(c, 0.95 * strength), [0.0, 0.0, 0.0, 0.45 * strength]);
    let wide = 0.13;
    let down = |x: f32, z: f32| {
        let p = at + Vec3::new(x, 0.0, z);
        Vec3::new(p.x, floor(p), p.z)
    };
    for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
        let long = (half.0.min(half.1) * 0.55).max(0.4);
        let mut bar = |x0: f32, z0: f32, x1: f32, z1: f32| {
            for (more, c) in [(0.035, dark), (0.0, line)] {
                let (a, b, d, e) = (x0 - more, z0 - more, x1 + more, z1 + more);
                band(s, [down(sx * a, sz * b), down(sx * d, sz * b), down(sx * d, sz * e), down(sx * a, sz * e)], [c; 4]);
            }
        };
        bar(half.0 - long, half.1, half.0 + wide, half.1 + wide);
        bar(half.0, half.1 - long, half.0 + wide, half.1);
    }
}

/// A round light on the ground, brightest at its rim.
pub fn aura(s: &mut Shape, at: Vec3, r: f32, c: Ink, strength: f32, floor: Floor) {
    const SIDES: u32 = 18;
    let rim = |i: u32, r: f32| {
        let a = i as f32 / SIDES as f32 * TAU;
        let p = at + Vec3::new(a.sin() * r, 0.0, a.cos() * r);
        Vec3::new(p.x, floor(p), p.z)
    };
    let (full, none) = (alpha(c, strength), alpha(c, 0.0));
    for i in 0..SIDES {
        let four = |a: f32, b: f32| [rim(i, a), rim(i, b), rim(i + 1, b), rim(i + 1, a)];
        band(s, four(r * 0.45, r), [none, full, full, none]);
        band(s, four(r, r * 1.25), [full, none, none, full]);
    }
}

/// A triangle and a square with a colour for each corner, without the arithmetic of `Shape` for normals nobody looks at.
pub fn fan(s: &mut Shape, p: [Vec3; 3], c: [Ink; 3]) {
    let first = s.places.len() as u32;
    for (p, c) in p.into_iter().zip(c) {
        push(s, p, c);
    }
    s.corners.extend([first, first + 1, first + 2]);
}
pub fn band(s: &mut Shape, p: [Vec3; 4], c: [Ink; 4]) {
    let first = s.places.len() as u32;
    for (p, c) in p.into_iter().zip(c) {
        push(s, p, c);
    }
    s.corners.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}
pub fn push(s: &mut Shape, p: Vec3, c: Ink) {
    s.places.push(p.into());
    s.normals.push([0.0, 1.0, 0.0]);
    s.colours.push(c);
}
