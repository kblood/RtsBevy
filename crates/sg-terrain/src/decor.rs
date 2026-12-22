//! Small things on the ground by `Cell::decor`, and rubble under the cliffs. All of it goes into the mesh of its chunk.

use crate::land::Land;
use crate::look::{BED, blend, chalk, grown, hash, outside, smooth};
use bevy::math::{Quat, Vec3};
use sg_contract::Ground;
use sg_maps::decor;
use sg_shape::{Ink, Shape, ink, shade};
use sg_view::TILE;
use std::f32::consts::{PI, TAU};

/// Always the same numbers for the same tile, one after the other.
struct Luck {
    x: i32,
    z: i32,
    nr: i32,
}
impl Luck {
    fn next(&mut self) -> f32 {
        self.nr += 1;
        hash(self.x, 100 + self.nr, self.z)
    }
    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next()
    }
    fn count(&mut self, low: i32, high: i32) -> i32 {
        low + (self.next() * (high - low + 1) as f32) as i32
    }
    fn pick(&mut self, of: &[u32]) -> Ink {
        ink(of[(self.next() * of.len() as f32) as usize % of.len()])
    }
    fn turn(&mut self) -> Quat {
        Quat::from_rotation_y(self.next() * TAU)
    }
    fn way(&mut self) -> Vec3 {
        let a = self.next() * TAU;
        Vec3::new(a.sin(), 0.0, a.cos())
    }
}

/// What stands on tile `x`, `z`.
pub fn tile(land: &Land, x: i32, z: i32, solid: &mut Shape) {
    let lot = land.at(x, z);
    let mut luck = Luck { x, z, nr: 0 };
    let middle = Vec3::new((x as f32 + 0.5) * TILE, 0.0, (z as f32 + 0.5) * TILE);
    let inside = x >= 0 && z >= 0 && x < land.wide && z < land.high;
    let mut s = Shape::default();
    // The place of a thing `off` from the middle of the tile, on the ground.
    let on = |off: Vec3| {
        let p = middle + off.clamp(Vec3::splat(-0.85), Vec3::splat(0.85));
        Vec3::new(p.x, land.height(p.x, p.z), p.z)
    };
    match lot.decor() {
        _ if !inside => {}
        decor::NONE => {}
        decor::GRASS => grass(&mut s, &mut luck, &on),
        decor::SHELLS => shells(&mut s, &mut luck, &on),
        decor::DRIFTWOOD => driftwood(&mut s, &mut luck, &on),
        decor::SCRAP => scrap(&mut s, &mut luck, &on),
        decor::CORAL => coral(&mut s, &mut luck, &on),
        decor::KELP => kelp(&mut s, &mut luck, &on, if lot.cell.ground == Ground::Deep { 1.35 } else { 0.8 }),
        decor::CRUST => crust(&mut s, &mut luck, &on),
        decor::SHARDS => shards(&mut s, &mut luck, &on),
        decor::NEEDLE => needle(&mut s, &mut luck, &on),
        decor::HULL => hull(&mut s, &mut luck, &on),
        _ => stones(&mut s, &mut luck, &on),
    }
    if lot.cell.ground == Ground::Land && !lot.cell.ramp && !lot.cell.blocked {
        rubble(land, x, z, &mut s, &mut luck, &on);
        // Where the sand is painted green something grows, whatever the map says.
        if lot.decor() == decor::NONE && !lot.cell.keep_free && luck.next() < 0.8 * grown(middle.x, middle.z, lot.cell.level) {
            grass(&mut s, &mut luck, &on);
        }
    }
    if s.is_empty() {
        return;
    }
    let far = land.outside(middle);
    if far > 0.0 {
        for c in &mut s.colours {
            *c = outside(*c, far);
        }
    }
    solid.add(&s, Vec3::ZERO, Quat::IDENTITY, 1.0);
}

/// A leaf seen from both sides, lit as the ground it stands on.
fn leaf(s: &mut Shape, foot: Vec3, tip: Vec3, wide: Vec3, c0: Ink, c1: Ink) {
    let first = s.places.len() as u32;
    for (p, c) in [(foot - wide, c0), (foot + wide, c0), (tip, c1)] {
        s.places.push(p.into());
        s.normals.push([0.0, 1.0, 0.0]);
        s.colours.push(c);
    }
    s.corners.extend([first, first + 1, first + 2, first, first + 2, first + 1]);
}
/// A lump with corners.
fn lump(s: &mut Shape, at: Vec3, r: Vec3, luck: &mut Luck, c: Ink) {
    let mut b = Shape::default();
    b.ball(Vec3::ZERO, Vec3::ONE, 6, c);
    let seed = (luck.next() * 9999.0) as i32;
    // Neighbouring faces share places, so chance goes by place.
    b.bend(|p| {
        let q = (p * 50.0).round().as_ivec3();
        p * (0.78 + 0.36 * hash(q.x + seed, q.y, q.z))
    });
    b.grain(seed as u32, 0.10);
    for (p, c) in b.places.iter().zip(&mut b.colours) {
        *c = shade(*c, 0.74 + 0.30 * smooth(-0.6, 0.8, p[1]));
    }
    let turn = luck.turn();
    s.put(&b, at, turn, r);
}

fn grass(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let (low, high) = (ink(0x6F7F45), luck.pick(&[0xBFC07A, 0xD9C883, 0xA9B878, 0xE0B98A]));
    for _ in 0..luck.count(2, 4) {
        let off = luck.way() * luck.between(0.0, 0.8);
        let (at, big) = (on(off), luck.between(0.95, 1.7));
        for _ in 0..luck.count(6, 9) {
            let way = luck.way();
            let tip = at + way * luck.between(0.12, 0.34) * big + Vec3::Y * luck.between(0.28, 0.55) * big;
            leaf(s, at + way * 0.05 - Vec3::Y * 0.03, tip, way.cross(Vec3::Y) * 0.05 * big, low, high);
        }
    }
}
fn stones(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let c = luck.pick(&[0xB9AFA6, 0x9C96A0, 0xC9B79C, 0xA68C78]);
    for nr in 0..luck.count(3, 6) {
        let r = if nr == 0 { luck.between(0.26, 0.42) } else { luck.between(0.09, 0.22) };
        let off = luck.way() * luck.between(0.1, 0.8);
        let flat = luck.between(0.55, 0.8);
        lump(s, on(off) + Vec3::Y * r * 0.3, Vec3::new(r, r * flat, r * 0.85), luck, c);
    }
}
fn shells(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    for _ in 0..luck.count(3, 5) {
        let off = luck.way() * luck.between(0.1, 0.8);
        let (at, r, turn) = (on(off) + Vec3::Y * 0.03, luck.between(0.13, 0.24), luck.turn());
        if luck.next() < 0.3 {
            // A starfish.
            let c = luck.pick(&[0xE8743B, 0xD8456A, 0xF0B24A]);
            for arm in 0..5 {
                let a = arm as f32 / 5.0 * TAU;
                let way = turn * Vec3::new(a.sin(), 0.0, a.cos());
                s.taper(at + way * 0.02, at + way * r * 1.3 + Vec3::Y * 0.01, r * 0.36, 0.015, 4, c);
            }
            continue;
        }
        // A fan of ribs, arched.
        let c = luck.pick(&[0xF6E3CC, 0xF0B9A6, 0xE9D7EA, 0xF3CF9A]);
        for rib in 0..6 {
            let edge = |k: i32| {
                let a = (k as f32 / 6.0 - 0.5) * 2.3;
                at + turn * Vec3::new(a.sin() * r, 0.02, a.cos() * r)
            };
            let top = at + turn * Vec3::new(0.0, r * 0.5, r * 0.45);
            let c = shade(c, if rib % 2 == 0 { 1.0 } else { 0.78 });
            s.tri_out([top, edge(rib), edge(rib + 1)], Vec3::Y, c);
            s.tri_out(
                [at, top, edge(if rib < 3 { 0 } else { 6 })],
                turn * Vec3::new(if rib < 3 { -1.0 } else { 1.0 }, 0.4, -0.4),
                shade(c, 0.8),
            );
        }
    }
}
fn driftwood(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let c = luck.pick(&[0xD8CBB4, 0xC4B295, 0xB8A890]);
    for nr in 0..luck.count(1, 3) {
        let off = luck.way() * luck.between(0.0, 0.45);
        let (at, turn) = (on(off), luck.turn());
        let (long, r) = if nr == 0 { (luck.between(1.3, 1.8), 0.13) } else { (luck.between(0.7, 1.1), 0.08) };
        let bow = luck.between(-0.25, 0.25);
        let points: Vec<Vec3> = (0..=4)
            .map(|k| {
                let t = k as f32 / 4.0 - 0.5;
                at + turn * Vec3::new(bow * (1.0 - 4.0 * t * t), r * 0.7 + (t + 0.5) * luck.between(0.0, 0.2), t * long)
            })
            .collect();
        s.tube(&points, r, r * 0.55, 5, c);
        // A broken branch.
        s.taper(points[2], points[2] + turn * Vec3::new(0.32, 0.30, 0.12), r * 0.5, 0.02, 4, shade(c, 0.9));
        s.taper(points[1], points[1] + turn * Vec3::new(-0.25, 0.22, -0.1), r * 0.4, 0.02, 4, shade(c, 0.86));
    }
    if luck.next() < 0.45 {
        // A lost coil of rope.
        let off = luck.way() * 0.7;
        let at = on(off);
        for (k, r) in [0.26, 0.25, 0.2].into_iter().enumerate() {
            let y = Vec3::Y * (0.05 + 0.08 * k as f32);
            let ring: Vec<Vec3> = (0..=8).map(|i| at + y + Quat::from_rotation_y(i as f32 / 8.0 * TAU) * Vec3::Z * r).collect();
            s.tube(&ring, 0.05, 0.05, 4, shade(ink(0xC79A55), 0.9 + 0.1 * k as f32));
        }
    }
}
const RUST: [u32; 4] = [0xA5502A, 0x8A4326, 0xBF6A35, 0x7A4A38];
const PAINT: [u32; 4] = [0x4C8A86, 0xC9B48A, 0x59708A, 0xB85C3A];
fn scrap(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let (rust, paint) = (luck.pick(&RUST), luck.pick(&PAINT));
    let (at, turn) = (on(Vec3::ZERO), luck.turn());
    match luck.count(0, 3) {
        0 => {
            // Ribs of a hull, half sunk in the sand.
            for k in 0..3 {
                let z = k as f32 * 0.55 - 0.55;
                let (big, lean) = (luck.between(0.7, 1.1), luck.between(-0.2, 0.2));
                let rib: Vec<Vec3> = (0..=5)
                    .map(|i| {
                        let a = i as f32 / 5.0 * PI * 0.62;
                        at + turn * Vec3::new(a.cos() * 0.85 - 0.3, a.sin() * 1.1 * big - 0.12, z + lean * a)
                    })
                    .collect();
                s.tube(&rib, 0.09, 0.05, 4, shade(rust, 0.85 + 0.1 * k as f32));
            }
            let plate = turn * Quat::from_rotation_z(0.9);
            s.block(at + turn * Vec3::new(0.62, 0.12, 0.0), Vec3::new(0.42, 0.04, 0.6), 0.02, plate, paint);
        }
        1 => {
            // A tilted plate with rivets and what has fallen off it.
            let lean = turn * Quat::from_rotation_x(luck.between(0.35, 0.7)) * Quat::from_rotation_z(0.2);
            let middle = at + Vec3::Y * 0.22;
            s.block(middle, Vec3::new(0.75, 0.05, 0.5), 0.03, lean, paint);
            s.block(middle + lean * Vec3::new(0.35, 0.05, 0.1), Vec3::new(0.3, 0.03, 0.32), 0.02, lean, rust);
            for k in [-0.6, -0.2, 0.2, 0.6] {
                s.cuboid(middle + lean * Vec3::new(k, 0.07, -0.4), Vec3::splat(0.045), lean, shade(rust, 1.3));
            }
            lump(s, on(luck_way(luck, 0.8)), Vec3::splat(0.14), luck, rust);
        }
        2 => {
            // A cog.
            let lean = turn * Quat::from_rotation_x(luck.between(0.15, 0.5));
            let middle = at + Vec3::Y * 0.16;
            s.taper(middle - lean * Vec3::Y * 0.09, middle + lean * Vec3::Y * 0.09, 0.5, 0.5, 10, rust);
            for k in 0..8 {
                let q = lean * Quat::from_rotation_y(k as f32 / 8.0 * TAU);
                s.cuboid(middle + q * Vec3::Z * 0.55, Vec3::new(0.09, 0.08, 0.1), q, shade(rust, 0.88));
            }
            let hub = middle + lean * Vec3::Y * 0.10;
            s.taper(hub, hub + lean * Vec3::Y * 0.08, 0.2, 0.16, 8, shade(paint, 0.8));
        }
        _ => {
            // A piece of pipe and a wheel.
            let along = turn * Vec3::X;
            let y = Vec3::Y * 0.2;
            s.taper(at + y - along * 0.8, at + y * 1.3 + along * 0.7, 0.22, 0.22, 8, rust);
            s.taper(at + y * 1.27 + along * 0.62, at + y * 1.32 + along * 0.80, 0.3, 0.3, 8, shade(paint, 0.9));
            s.taper(at + y * 1.32 + along * 0.80, at + y * 1.32 + along * 0.81, 0.18, 0.18, 8, ink(0x2A2320));
            let wheel = at + turn * Vec3::new(-0.2, 0.1, 0.6);
            s.taper(wheel, wheel + Vec3::Y * 0.1, 0.3, 0.27, 9, ink(0x4A4548));
            s.taper(wheel + Vec3::Y * 0.1, wheel + Vec3::Y * 0.13, 0.14, 0.12, 6, shade(rust, 1.2));
        }
    }
}
fn luck_way(luck: &mut Luck, far: f32) -> Vec3 {
    luck.way() * far
}
fn coral(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    for _ in 0..luck.count(2, 3) {
        let c = luck.pick(&[0xF08A74, 0xD977A8, 0xF2B25C, 0x9B7BD0, 0xE86A62]);
        let at = on(luck_way(luck, 0.6));
        if luck.next() < 0.35 {
            // Brain coral: a low dome.
            let r = luck.between(0.22, 0.38);
            lump(s, at + Vec3::Y * r * 0.2, Vec3::new(r, r * 0.75, r), luck, c);
            continue;
        }
        for _ in 0..luck.count(4, 7) {
            let way = luck.way();
            let bend = at + way * luck.between(0.06, 0.2) + Vec3::Y * luck.between(0.14, 0.26);
            let tip = bend + way * luck.between(0.02, 0.16) + Vec3::Y * luck.between(0.12, 0.3);
            s.taper(at - Vec3::Y * 0.03, bend, 0.065, 0.05, 5, shade(c, 0.8));
            s.taper(bend, tip, 0.05, 0.035, 5, c);
            s.ball(tip, Vec3::splat(0.055), 5, blend(c, ink(0xFFF3E0), 0.55));
        }
    }
}
fn kelp(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3, high: f32) {
    let (low, tip) = (ink(0x3D5A34), luck.pick(&[0x8E9A3C, 0x6F9A4E, 0xA8873A]));
    for _ in 0..luck.count(2, 3) {
        let at = on(luck_way(luck, 0.6));
        for _ in 0..luck.count(4, 6) {
            let (way, lean, big) = (luck.way(), luck.between(0.05, 0.35), luck.between(0.7, 1.15) * high);
            let wide = way.cross(Vec3::Y) * 0.075;
            let middle = at + way * lean * 0.3 + Vec3::Y * big * 0.55;
            leaf(s, at, middle + way * 0.02, wide * 1.3, low, blend(low, tip, 0.6));
            leaf(s, middle - Vec3::Y * big * 0.25, middle + way * lean + Vec3::Y * big * 0.42, wide, blend(low, tip, 0.4), tip);
        }
    }
}
fn crust(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    for _ in 0..luck.count(3, 5) {
        let at = on(luck_way(luck, 0.75));
        s.plate(at + Vec3::Y * 0.045, luck.between(0.2, 0.34), 7, ink(0xF7EDEA), ink(0xDCC3B4));
        for _ in 0..luck.count(2, 4) {
            let way = luck.way();
            let c = luck.pick(&[0xF6DADA, 0xFFF2F0, 0xE9BFC4]);
            s.taper(at + way * 0.08, at + way * luck.between(0.12, 0.2) + Vec3::Y * luck.between(0.12, 0.28), 0.055, 0.0, 5, c);
        }
    }
}
fn shards(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    for _ in 0..luck.count(3, 5) {
        let c = shade(luck.pick(&[0xFF5A48, 0xFFD23E, 0x4F96FF, 0x3FE07A, 0xB05CFF]), 1.25);
        let at = on(luck_way(luck, 0.65));
        let turn = luck.turn() * Quat::from_rotation_x(luck.between(-0.6, 0.6));
        let (high, wide) = (luck.between(0.3, 0.75), luck.between(0.12, 0.24));
        let (l, r) = (turn * Vec3::X * wide, turn * Vec3::Z * 0.035);
        let (top, skew) = (turn * Vec3::Y * high, turn * Vec3::X * wide * 0.5);
        for side in [1.0, -1.0] {
            let d = r * side;
            s.quad_out([at - l + d, at + l + d, at + top * 0.7 + l * 0.8 + d, at + top * 0.55 - l + d], d, c);
            s.tri_out([at + top * 0.55 - l + d, at + top * 0.7 + l * 0.8 + d, at + top + skew], d, shade(c, 1.15));
        }
        for (a, b) in [(at - l, at + top * 0.55 - l), (at + l, at + top * 0.7 + l * 0.8)] {
            s.quad_out([a - r, a + r, b + r, b - r], a - at, blend(c, ink(0xFFFFFF), 0.5));
        }
    }
}
fn needle(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let at = on(Vec3::ZERO) - Vec3::Y * 0.5;
    let (high, r) = (luck.between(3.0, 4.6), luck.between(0.65, 0.95));
    let rows = (high / BED) as i32;
    let level = (at.y / BED).floor() as i32;
    let rings: Vec<(f32, f32)> = (0..=rows)
        .map(|k| {
            let t = k as f32 / rows as f32;
            // Wind has eaten its waist.
            let waist = 1.0 - 0.38 * (t * PI).sin().powi(2);
            let cap = if k == rows { 0.0 } else { 1.0 - 0.25 * t };
            (r * waist * cap * (0.9 + 0.22 * luck.next()), k as f32 * BED)
        })
        .collect();
    let bands: Vec<Ink> = (0..rows).map(|k| shade(chalk(level + k), 0.8 + 0.25 * k as f32 / rows as f32)).collect();
    let mut n = Shape::default();
    n.lathe(Vec3::ZERO, &rings, 7, &bands);
    let (lean, seed) = (luck.way() * 0.12, luck.nr);
    n.bend(|p| {
        let q = (p * 40.0).round().as_ivec3();
        p + lean * p.y + Vec3::new(hash(q.x, seed, q.z) - 0.5, 0.0, hash(q.z, seed, q.x) - 0.5) * 0.18
    });
    s.add(&n, at, Quat::IDENTITY, 1.0);
    for _ in 0..3 {
        let foot = on(luck_way(luck, 0.8));
        let r = luck.between(0.25, 0.45);
        lump(s, foot + Vec3::Y * 0.1, Vec3::new(r, r * 0.8, r), luck, chalk(level + 1));
    }
}
fn hull(s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let (at, turn) = (on(Vec3::ZERO) - Vec3::Y * 0.3, luck.turn());
    let (rust, paint) = (luck.pick(&RUST), luck.pick(&PAINT));
    // Ribs like those of a whale, a keel, and plates that still hang on.
    let rib = |k: i32, a: f32, r: f32| {
        let big = 1.0 - 0.12 * (k - 1).abs() as f32;
        turn * Vec3::new(a.cos() * r * big, a.sin() * r * 1.5 * big, k as f32 * 0.85 - 1.3)
    };
    for k in 0..4 {
        let whole = luck.between(0.62, 0.98);
        for side in 0..2 {
            let bow: Vec<Vec3> = (0..=6)
                .map(|i| {
                    let t = i as f32 / 6.0 * PI * 0.5 * whole;
                    at + rib(k, if side == 0 { t } else { PI - t }, 1.7)
                })
                .collect();
            s.tube(&bow, 0.15, 0.08, 5, shade(rust, 0.8 + 0.12 * k as f32));
        }
    }
    for k in 0..3 {
        if luck.next() < 0.3 {
            continue;
        }
        let (from, to) = (luck.between(0.1, 0.4), luck.between(0.7, 1.1));
        let flip = |a: f32| if k % 2 == 0 { a } else { PI - a };
        let c = if luck.next() < 0.5 { paint } else { shade(rust, 1.15) };
        for i in 0..3 {
            let a = |n: i32| flip(from + (to - from) * n as f32 / 3.0);
            let p = [rib(k, a(i), 1.78), rib(k + 1, a(i), 1.78), rib(k + 1, a(i + 1), 1.78), rib(k, a(i + 1), 1.78)].map(|p| at + p);
            let out = p[0] - at;
            s.quad_out(p, out, shade(c, 0.9 + 0.08 * i as f32));
            s.quad_out(p, -out, shade(c, 0.5));
        }
    }
    s.block(at + Vec3::Y * 0.35, Vec3::new(0.16, 0.16, 1.7), 0.05, turn, shade(rust, 0.7));
}
/// Blocks of chalk that have come down lie where a wall begins.
fn rubble(land: &Land, x: i32, z: i32, s: &mut Shape, luck: &mut Luck, on: &impl Fn(Vec3) -> Vec3) {
    let mine = land.at(x, z);
    for (a, b) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        let l = land.at(x + a, z + b);
        if l.cell.level <= mine.cell.level || l.cell.ramp || luck.next() > 0.4 {
            continue;
        }
        let (way, side) = (Vec3::new(a as f32, 0.0, b as f32), Vec3::new(b as f32, 0.0, a as f32));
        for _ in 0..luck.count(1, 3) {
            let off = way * luck.between(0.42, 0.75) + side * luck.between(-0.8, 0.8);
            let r = luck.between(0.12, 0.34);
            let c = chalk(luck.count(0, 6));
            lump(s, on(off) + Vec3::Y * r * 0.3, Vec3::new(r, r * 0.8, r * 0.9), luck, c);
        }
    }
}
