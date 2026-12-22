//! Flat, see-through shapes on the ground that show what a click would do. They follow slopes and are painted relative to a middle.

use bevy::math::Vec3;
use sg_contract::Map;
use sg_shape::{Ink, Shape, alpha};
use sg_view::{height, pos_at};
use std::f32::consts::TAU;

/// Colours of the previews.
pub mod hue {
    pub const GOOD: u32 = 0x7CE38B;
    pub const BAD: u32 = 0xF0553A;
    pub const SPELL: u32 = 0xB58CFF;
    pub const PLAIN: u32 = 0xFFE9C2;
    pub const WET: u32 = 0x3FD8D0;
    pub const GUN: u32 = 0xFFC24A;
}
/// Over the ground, so that nothing flickers.
const LIFT: f32 = 0.09;

pub struct Sketch<'a> {
    pub shape: Shape,
    pub map: &'a Map,
    /// The place of the entity that carries the mesh.
    pub base: Vec3,
}
impl Sketch<'_> {
    pub fn down(&self, p: Vec3) -> f32 {
        height(self.map, pos_at(p))
    }
    fn on(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x, self.down(p) + LIFT, p.z) - self.base
    }
    /// Corners in any order round the rim: these shapes are seen from both sides.
    fn quad(&mut self, p: [Vec3; 4], c: [Ink; 4]) {
        let first = self.shape.places.len() as u32;
        for (p, c) in p.into_iter().zip(c) {
            self.shape.places.push(p.into());
            self.shape.normals.push([0.0, 1.0, 0.0]);
            self.shape.colours.push(c);
        }
        self.shape.corners.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    /// A flat rectangle at height `y`.
    pub fn plate(&mut self, x: [f32; 2], z: [f32; 2], y: f32, c: Ink) {
        let p = [(x[0], z[0]), (x[0], z[1]), (x[1], z[1]), (x[1], z[0])].map(|(x, z)| Vec3::new(x, y + LIFT, z) - self.base);
        self.quad(p, [c; 4]);
    }
    /// Its border, `wide` metres inwards.
    pub fn frame(&mut self, x: [f32; 2], z: [f32; 2], y: f32, wide: f32, c: Ink) {
        self.plate(x, [z[0], z[0] + wide], y, c);
        self.plate(x, [z[1] - wide, z[1]], y, c);
        self.plate([x[0], x[0] + wide], [z[0] + wide, z[1] - wide], y, c);
        self.plate([x[1] - wide, x[1]], [z[0] + wide, z[1] - wide], y, c);
    }
    /// The four walls of a box; bright at the foot, fading upwards.
    pub fn walls(&mut self, x: [f32; 2], z: [f32; 2], y: f32, high: f32, c: Ink) {
        let corners = [(x[0], z[0]), (x[1], z[0]), (x[1], z[1]), (x[0], z[1])];
        let none = alpha(c, 0.0);
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let at = |(x, z): (f32, f32), up: f32| Vec3::new(x, y + up, z) - self.base;
            let p = [at(a, 0.0), at(b, 0.0), at(b, high), at(a, high)];
            self.quad(p, [c, c, none, none]);
        }
    }
    /// A ring from radius to radius, each with its colour; of every `of` pieces only the first `on` are there.
    pub fn ring(&mut self, middle: Vec3, r: [f32; 2], (on, of): (u32, u32), c: [Ink; 2]) {
        let sides = ((r[1] * 6.0) as u32).clamp(20, 120).next_multiple_of(of.max(1));
        let at = |i: u32, r: f32| {
            let a = i as f32 / sides as f32 * TAU;
            middle + Vec3::new(a.sin(), 0.0, a.cos()) * r
        };
        for i in (0..sides).filter(|i| i % of.max(1) < on) {
            let p = [at(i, r[0]), at(i, r[1]), at(i + 1, r[1]), at(i + 1, r[0])].map(|p| self.on(p));
            self.quad(p, [c[0], c[1], c[1], c[0]]);
        }
    }
    /// How far something reaches: a line with a soft inside.
    pub fn reach(&mut self, middle: Vec3, r: f32, c: Ink) {
        self.ring(middle, [r - 0.1, r], (1, 1), [alpha(c, 0.75); 2]);
        self.ring(middle, [r * 0.72, r - 0.1], (1, 1), [alpha(c, 0.0), alpha(c, 0.16)]);
    }
    /// A dashed way over the ground.
    pub fn way(&mut self, from: Vec3, to: Vec3, c: Ink) {
        let (from, to) = (Vec3::new(from.x, 0.0, from.z), Vec3::new(to.x, 0.0, to.z));
        let far = from.distance(to);
        if far < 0.5 {
            return;
        }
        let along = (to - from) / far;
        let side = Vec3::new(-along.z, 0.0, along.x) * 0.07;
        // Far ways get longer dashes, so that none costs much.
        let step = (far / 40.0).max(0.9);
        let mut at = 0.0;
        while at < far {
            let (a, b) = (from + along * at, from + along * (at + step * 0.6).min(far));
            let p = [a - side, a + side, b + side, b - side].map(|p| self.on(p));
            self.quad(p, [c; 4]);
            at += step;
        }
    }
    /// A pole with a pennant.
    pub fn flag(&mut self, foot: Vec3, c: Ink) {
        let foot = self.on(foot);
        let at = |x: f32, y: f32| foot + Vec3::new(x, y, 0.0);
        let (pole, cloth) = (alpha(c, 0.95), alpha(c, 0.8));
        self.quad([at(-0.05, 0.0), at(0.05, 0.0), at(0.05, 2.1), at(-0.05, 2.1)], [pole; 4]);
        self.quad([at(0.05, 1.3), at(0.95, 1.55), at(0.95, 1.8), at(0.05, 2.05)], [cloth; 4]);
    }
}
