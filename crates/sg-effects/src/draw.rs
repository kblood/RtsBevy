//! From bits to triangles that face the camera. There are no textures: softness is a corner without alpha.

use crate::pool::*;
use bevy::math::{Quat, Vec3};
use sg_shape::{Ink, Shape, shade};
use std::f32::consts::TAU;

/// Two buffers that become the two meshes, and the camera they are drawn for.
#[derive(Debug, Default)]
pub struct Brush {
    pub ghost: Shape,
    pub spark: Shape,
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    /// More corners on round things.
    pub fine: bool,
}
impl Brush {
    pub fn on(&mut self, add: bool) -> &mut Shape {
        if add { &mut self.spark } else { &mut self.ghost }
    }
    pub fn empty(&mut self) {
        for s in [&mut self.ghost, &mut self.spark] {
            s.places.clear();
            s.normals.clear();
            s.colours.clear();
            s.corners.clear();
        }
    }
}

pub fn corner(s: &mut Shape, p: Vec3, c: Ink) -> u32 {
    let nr = s.places.len() as u32;
    s.places.push(p.to_array());
    s.normals.push([0.0, 1.0, 0.0]);
    s.colours.push(c);
    nr
}
pub fn tri(s: &mut Shape, p: [Vec3; 3], c: [Ink; 3]) {
    for (p, c) in p.into_iter().zip(c) {
        let nr = corner(s, p, c);
        s.corners.push(nr);
    }
}
pub fn face(s: &mut Shape, p: [Vec3; 4], c: [Ink; 4]) {
    let first = s.places.len() as u32;
    for (p, c) in p.into_iter().zip(c) {
        corner(s, p, c);
    }
    s.corners.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
}
/// An ellipse with half axes `a` and `b`: one colour in the middle, another at the rim.
pub fn blob(s: &mut Shape, at: Vec3, a: Vec3, b: Vec3, sides: u32, inside: Ink, rim: Ink) {
    let middle = corner(s, at, inside);
    for i in 0..sides {
        let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
        corner(s, at + a * cos + b * sin, rim);
        s.corners.extend([middle, middle + 1 + i, middle + 1 + (i + 1) % sides]);
    }
}
/// Light that falls off as light does: strong in the middle, wide and faint outside.
pub fn glow(s: &mut Shape, at: Vec3, a: Vec3, b: Vec3, sides: u32, c: Ink) {
    let middle = corner(s, at, c);
    for (far, ink) in [(0.36, thin(c, c[3] * 0.34)), (1.0, clear(c))] {
        for i in 0..sides {
            let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
            corner(s, at + (a * cos + b * sin) * far, ink);
        }
    }
    sew(s, middle, sides);
}
/// A drop with a long tip: `y` is where it points, `bend` where the tip goes.
fn tongue(s: &mut Shape, at: Vec3, x: Vec3, y: Vec3, bend: Vec3, c: Ink, inside: f32) {
    const EDGE: [(f32, f32); 9] =
        [(0.0, -0.75), (0.55, -0.5), (0.72, 0.0), (0.42, 0.75), (0.0, 1.9), (-0.42, 0.75), (-0.72, 0.0), (-0.55, -0.5), (0.0, -0.75)];
    let middle = corner(s, at, c);
    let rows = |far: f32| EDGE.map(|(u, v)| at + (x * u + y * v + bend * v.max(0.0).powi(2) * 0.35) * far);
    for p in rows(0.62) {
        corner(s, p, thin(c, c[3] * inside));
    }
    for p in rows(1.0) {
        corner(s, p, clear(c));
    }
    for i in 0..8 {
        let (near, far) = (middle + 1 + i, middle + 10 + i);
        s.corners.extend([middle, near, near + 1, near, far, far + 1, near, far + 1, near + 1]);
    }
}
/// Dust or smoke: uneven at its edge, lighter where the lamps above meet it, darker below.
fn puff(s: &mut Shape, at: Vec3, [a, b, up]: [Vec3; 3], sides: u32, c: Ink, seed: f32) {
    let middle = corner(s, at + up * 0.22, thin(shade(c, 1.45), c[3]));
    let high = up.normalize_or(Vec3::Y);
    for (far, alpha) in [(0.55, 0.62), (1.0, 0.0)] {
        for i in 0..sides {
            let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
            let out = (a * cos + b * sin) * (1.0 + 0.2 * (seed + i as f32 * 2.4).sin());
            let lit = 0.95 + 0.45 * out.normalize_or_zero().dot(high);
            corner(s, at + out * far, thin(shade(c, lit), c[3] * alpha));
        }
    }
    sew(s, middle, sides);
}
/// A middle, and two rings of corners round it.
fn sew(s: &mut Shape, middle: u32, sides: u32) {
    let (near, far) = (middle + 1, middle + 1 + sides);
    for i in 0..sides {
        let k = (i + 1) % sides;
        s.corners.extend([middle, near + i, near + k, near + i, far + i, far + k, near + i, far + k, near + k]);
    }
}
/// A broken stone: eight uneven sides, of which about four are seen.
pub fn rock(s: &mut Shape, at: Vec3, half: Vec3, turn: Quat, c: Ink, eye: Vec3) {
    let axes = [turn * Vec3::X * half.x, turn * Vec3::Y * half.y, turn * Vec3::Z * half.z];
    for i in 0..8u32 {
        let end = |k: usize, short: f32| axes[k] * if (i >> k) & 1 == 0 { 1.0 } else { -short };
        let (a, b, d) = (end(0, 0.7), end(1, 0.55), end(2, 0.85));
        let n = (b - a).cross(d - a).normalize_or(Vec3::Y);
        let n = if n.dot(a + b + d) < 0.0 { -n } else { n };
        if n.dot(eye - at - a) > 0.0 {
            let lit = light(n);
            tri(s, [at + a, at + b, at + d], [lit, lit * 1.12, lit * 0.88].map(|by| thin(shade(c, by), c[3])));
        }
    }
}
/// Rows of N corners, sewn together one after another.
pub fn band<const N: usize>(s: &mut Shape, rows: impl IntoIterator<Item = [(Vec3, Ink); N]>) {
    let mut last = None;
    for row in rows {
        let first = s.places.len() as u32;
        for (p, c) in row {
            corner(s, p, c);
        }
        if let Some(l) = last {
            for i in 0..N as u32 - 1 {
                s.corners.extend([l + i, first + i, first + i + 1, l + i, first + i + 1, l + i + 1]);
            }
        }
        last = Some(first);
    }
}
/// A line with soft edges that turns its flat side to the eye. `width` and `ink` get 0 at the beginning and 1 at the end.
pub fn ribbon(s: &mut Shape, points: &[Vec3], eye: Vec3, width: impl Fn(f32) -> f32, ink: impl Fn(f32) -> Ink) {
    let last = points.len().saturating_sub(1);
    if last == 0 {
        return;
    }
    let rows = (0..=last).map(|i| {
        let (p, t) = (points[i], i as f32 / last as f32);
        let along = points[(i + 1).min(last)] - points[i.saturating_sub(1)];
        let side = along.cross(eye - p).normalize_or_zero() * width(t).max(eye.distance(p) * 0.0021);
        let c = ink(t);
        [(p - side, clear(c)), (p, c), (p + side, clear(c))]
    });
    band(s, rows);
}
/// A small box: only the three sides that the eye sees, each with its own light.
pub fn lump(s: &mut Shape, at: Vec3, half: Vec3, turn: Quat, c: Ink, eye: Vec3) {
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        let n = turn * axis;
        let n = if n.dot(eye - at) < 0.0 { -n } else { n };
        let (u, v) = (Vec3::new(axis.z, axis.x, axis.y), Vec3::new(axis.y, axis.z, axis.x));
        let (a, b) = (turn * (u * half), turn * (v * half));
        let middle = at + n * axis.dot(half);
        let lit = thin(shade(c, light(n)), c[3]);
        face(s, [middle - a - b, middle + a - b, middle + a + b, middle - a + b], [lit; 4]);
    }
}
/// How bright a side is: lamps hang above, a little to the west.
pub fn light(n: Vec3) -> f32 {
    0.68 + 0.42 * n.dot(Vec3::new(-0.36, 0.86, 0.36))
}

pub fn bit(b: &Bit, to: &mut Brush) {
    if b.age < 0.0 {
        return;
    }
    let t = (b.age / b.life.max(0.001)).clamp(0.0, 1.0);
    let size = b.size + (b.grow - b.size) * t;
    let mut c = mix(b.ink, b.end, t);
    c[3] *= match b.form {
        // Drawn for one frame, by somebody who draws it again in the next.
        _ if b.life <= 0.0 => 1.0,
        Form::Soft => (t * 8.0 + 0.25).min(1.0) * (1.0 - t * t),
        form if form.is_solid() => ((1.0 - t) * 4.0).min(1.0),
        _ => 1.0 - t * t,
    };
    if c[3] < 0.004 || size < 0.002 {
        return;
    }
    let (right, up, eye, fine) = (to.right, to.up, to.eye, to.fine);
    // What is right before the eye would cover the whole picture.
    let near = b.at.distance(eye);
    c[3] *= ((near - 0.8) * 0.5).clamp(0.0, 1.0);
    if c[3] < 0.004 {
        return;
    }
    let to_eye = (eye - b.at) / near;
    // From high above small things would be lost: the further away, the larger they are drawn.
    let size = size * (1.0 + (near / 15.0 - 1.0).clamp(0.0, 1.3) * (1.0 - size * 1.6).clamp(0.0, 1.0));
    let s = to.on(b.add);
    // Two axes across the view, turned with the bit; and a tumbling turn in space.
    let (sin, cos) = b.turn.sin_cos();
    let (x, y) = (right * cos + up * sin, up * cos - right * sin);
    let tumble = || Quat::from_axis_angle((right * 0.6 + Vec3::Y * 0.5 + x * 0.4).normalize_or(Vec3::Y), b.turn);
    let at = b.at;
    match b.form {
        Form::Soft if size < 0.07 => blob(s, at, x * size, y * size, 6, c, clear(c)),
        Form::Soft => {
            let sides = if size > 0.4 {
                14
            } else if fine || size > 0.18 {
                11
            } else {
                8
            };
            if b.add {
                glow(s, at, x * size, y * size, sides, c);
            } else {
                puff(s, at, [x * size, y * size, up * size], sides, c, b.life * 91.0);
            }
        }
        Form::Flame => {
            // Its tip runs ahead and wavers; a small bright tongue lies in the large dark one.
            let flat = b.go - to_eye * b.go.dot(to_eye);
            let way = (flat + up * 0.6).normalize_or(up);
            let side = way.cross(to_eye).normalize_or(right);
            let bend = side * (b.turn * 3.0).sin() * 0.35;
            if b.add {
                // Light alone turns white over bright sand: the large tongue covers it with deep orange.
                let deep = thin(shade(c, 0.42), (c[3] * 0.95).min(0.9));
                tongue(&mut to.ghost, at, side * size * 1.1, way * size * 1.1, bend * size, deep, 0.7);
                let heart = pale(shade(c, 0.8), 0.12);
                tongue(&mut to.spark, at - way * size * 0.12, side * size * 0.62, way * size * 0.66, bend * size * 0.6, heart, 0.7);
            } else {
                tongue(&mut to.ghost, at, side * size, way * size, bend * size, c, 0.55);
            }
        }
        Form::Drop => {
            // Round in front, the rest is drawn out behind it; wet, so the lamps above show in it.
            let flat = b.go - to_eye * b.go.dot(to_eye);
            let back = -flat.normalize_or(-up);
            let side = back.cross(to_eye).normalize_or(right);
            tongue(s, at, side * size * 1.5, back * size * 1.2, Vec3::ZERO, thin(shade(c, 0.4), c[3]), 1.0);
            tongue(s, at, side * size * 1.1, back * size * 0.9, Vec3::ZERO, c, 0.9);
            let shine = pale(shade(c, 1.6), 0.5);
            blob(s, at + (up - right * 0.7) * size * 0.32, right * size * 0.26, up * size * 0.2, 6, shine, clear(shine));
        }
        Form::Streak => {
            let way = b.go.normalize_or(up);
            let long = way * (size * 1.5 + b.go.length() * 0.05).min(size * 9.0);
            let side = way.cross(eye - at).normalize_or(right) * size;
            let head = at + long * 0.3;
            let first = corner(s, at - long, clear(c));
            corner(s, at - side, thin(c, c[3] * 0.25));
            corner(s, head, c);
            corner(s, at + side, thin(c, c[3] * 0.25));
            corner(s, at, if b.add { pale(c, 0.55) } else { c });
            s.corners.extend([
                first,
                first + 1,
                first + 4,
                first + 1,
                first + 2,
                first + 4,
                first + 2,
                first + 3,
                first + 4,
                first + 3,
                first,
                first + 4,
            ]);
        }
        Form::Star => star(s, at, x * size, y * size, c),
        Form::Chunk => rock(s, at, Vec3::new(1.15, 0.85, 1.0) * size, tumble(), c, eye),
        Form::Splinter => lump(s, at, Vec3::new(0.35, 2.6, 0.35) * size, tumble(), c, eye),
        Form::Pane => {
            // Glass: a dark edge of lead, clear colour inside, and a flash when it looks at the lamp.
            let q = tumble();
            let (a, b, n) = (q * Vec3::X * size, q * Vec3::Y * size, q * Vec3::Z);
            let flat = n.dot(to_eye).abs();
            let c = thin(shade(c, 0.55 + 1.9 * flat.powi(8)), c[3] * 0.85);
            let p = [at - b * 1.3, at + a * 0.8 - b * 0.2, at + a * 0.2 + b * 1.1, at - a * 0.75 + b * 0.35];
            face(s, p, [shade(c, 0.6), c, shade(c, 1.35), c]);
        }
        Form::Bubble => {
            let rows = (0..=10).map(|i| {
                let (sin, cos) = (i as f32 / 10.0 * TAU).sin_cos();
                let out = (right * cos + up * sin) * size;
                [(at + out * 0.62, thin(c, c[3] * 0.12)), (at + out * 0.93, c), (at + out * 1.08, clear(c))]
            });
            band(s, rows);
            let spot = at + (up * 0.42 - right * 0.36) * size;
            blob(s, spot, right * size * 0.2, up * size * 0.14, 6, pale(c, 0.9), clear(c));
        }
        Form::Wheel => {
            // Rolls along its way: the axle lies across it.
            let way = Vec3::new(b.go.x, 0.0, b.go.z).normalize_or(right);
            let axle = way.cross(Vec3::Y);
            let n = if axle.dot(to_eye) < 0.0 { -axle } else { axle };
            let (sin, cos) = b.turn.sin_cos();
            let (a, u) = (way * cos + Vec3::Y * sin, Vec3::Y * cos - way * sin);
            blob(s, at - n * size * 0.3, a * size, u * size, 9, shade(c, 0.4), shade(c, 0.55));
            blob(s, at + n * size * 0.3, a * size, u * size, 9, shade(c, 1.1), c);
            blob(
                s,
                at + n * size * 0.34,
                a * size * 0.5,
                u * size * 0.3,
                6,
                thin([0.5, 0.44, 0.3, 1.0], c[3]),
                thin([0.34, 0.3, 0.2, 1.0], c[3]),
            );
        }
        Form::Plus => {
            let (x, y) = (right * size, up * size);
            for (a, b) in [(x, y * 0.32), (x * 0.32, y)] {
                face(s, [at - a - b, at + a - b, at + a + b, at - a + b], [c; 4]);
            }
        }
        Form::Ripple => ring(s, at, size, 0.35, 12, c),
    }
}

/// Four long points with a bright middle.
pub fn star(s: &mut Shape, at: Vec3, x: Vec3, y: Vec3, c: Ink) {
    let middle = corner(s, at, c);
    for i in 0..8u32 {
        let (sin, cos) = (i as f32 / 8.0 * TAU).sin_cos();
        let far = if i % 2 == 0 { 1.0 } else { 0.13 };
        corner(s, at + (x * cos + y * sin) * far, thin(c, if i % 2 == 0 { 0.0 } else { c[3] * 0.5 }));
        s.corners.extend([middle, middle + 1 + i, middle + 1 + (i + 1) % 8]);
    }
}
/// On the ground, soft inside, sharp outside. `thick` is a share of the radius.
pub fn ring(s: &mut Shape, at: Vec3, radius: f32, thick: f32, sides: u32, c: Ink) {
    // However large it grows, it stays a line with a little light behind it.
    let wide = (thick * radius).min(0.5);
    let rows = (0..=sides).map(|i| {
        let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
        let way = Vec3::new(sin, 0.0, cos);
        let far = |inwards: f32| at + way * (radius - wide * inwards);
        [(far(1.0), clear(c)), (far(0.4), thin(c, c[3] * 0.18)), (far(0.11), pale(c, 0.35)), (far(0.0), clear(c))]
    });
    band(s, rows);
}
