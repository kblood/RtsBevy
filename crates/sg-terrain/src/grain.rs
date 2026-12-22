//! Small pictures that are computed at the start and repeat without a seam: the skin of sand, of water, and light in ripples.

use crate::look::{hash, smooth};
use std::f32::consts::TAU;

/// Dots along a side.
pub const SIZE: usize = 256;

/// Soft spots that repeat after `period` cells. 0 to 1.
fn cloud(u: f32, v: f32, period: i32, seed: i32) -> f32 {
    let (x, y) = (u * period as f32, v * period as f32);
    let (x0, y0) = (x.floor(), y.floor());
    let (a, b) = (smooth(0.0, 1.0, x - x0), smooth(0.0, 1.0, y - y0));
    let at = |i: i32, j: i32| hash((x0 as i32 + i).rem_euclid(period), seed, (y0 as i32 + j).rem_euclid(period));
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * a;
    let low = at(0, 1) + (at(1, 1) - at(0, 1)) * a;
    top + (low - top) * b
}
/// How far a place is from the border between two cells of a random net; 0 on the border.
fn cells(x: f32, y: f32, period: i32, seed: i32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (mut first, mut second) = (9.0_f32, 9.0_f32);
    for j in -1..=1 {
        for i in -1..=1 {
            let (a, b) = ((x0 + i).rem_euclid(period), (y0 + j).rem_euclid(period));
            let (px, py) = ((x0 + i) as f32 + hash(a, seed, b), (y0 + j) as f32 + hash(a, seed + 1, b));
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < first {
                (first, second) = (d, first);
            } else {
                second = second.min(d);
            }
        }
    }
    second - first
}

/// Heights of blown sand: soft ripples, and grains.
fn sand(u: f32, v: f32) -> f32 {
    let bend = cloud(u, v, 4, 41) * 0.35 + cloud(u, v, 11, 42) * 0.08;
    let wave = ((v * 9.0 + u * 2.0 + bend * 2.0) * TAU).sin() * 0.5 + 0.5;
    wave * wave * 0.0045 * (0.3 + 0.7 * cloud(u, v, 5, 43)) + cloud(u, v, 61, 44) * 0.0012 + cloud(u, v, 128, 45) * 0.0005
}
/// Heights of small waves from several sides.
fn waves(u: f32, v: f32) -> f32 {
    let wave = |a: f32, b: f32, from: f32| ((u * a + v * b + from) * TAU).sin() * 0.5 + 0.5;
    let bend = cloud(u, v, 5, 51) * 0.5;
    let long = wave(3.0, 1.0, bend) * 0.010 + wave(-2.0, 4.0, bend * 1.3) * 0.008;
    long + wave(7.0, 5.0, bend) * 0.003 + wave(-9.0, 6.0, 0.3 + bend) * 0.0025 + cloud(u, v, 31, 52) * 0.002
}
/// Bright lines on black, as light through ripples draws them.
pub fn glint(u: f32, v: f32) -> [f32; 3] {
    let bend = cloud(u, v, 5, 31);
    let line = 1.0 - smooth(0.0, 0.30, cells(u * 6.0 + bend * 1.6, v * 6.0 + bend * 1.2, 6, 32));
    let v = line * line * line * (0.04 + 0.96 * smooth(0.42, 0.85, cloud(u, v, 4, 33)));
    [v, v, v]
}

/// A picture of the way a surface looks at each dot, from its heights.
fn slopes(high: impl Fn(f32, f32) -> f32) -> impl Fn(f32, f32) -> [f32; 3] {
    move |u, v| {
        let d = 1.0 / SIZE as f32;
        let (x, y) = ((high(u - d, v) - high(u + d, v)) / (2.0 * d), (high(u, v - d) - high(u, v + d)) / (2.0 * d));
        let long = (x * x + y * y + 1.0).sqrt();
        [x / long * 0.5 + 0.5, y / long * 0.5 + 0.5, 1.0 / long * 0.5 + 0.5]
    }
}
pub fn sand_skin(u: f32, v: f32) -> [f32; 3] {
    slopes(sand)(u, v)
}
pub fn water_skin(u: f32, v: f32) -> [f32; 3] {
    slopes(waves)(u, v)
}

/// The picture and all smaller ones after it, down to one dot, and how many there are. The bytes are linear.
pub fn picture(of: impl Fn(f32, f32) -> [f32; 3]) -> (Vec<u8>, u32) {
    let place = |i: usize| (i as f32 + 0.5) / SIZE as f32;
    let mut level: Vec<[f32; 3]> = (0..SIZE * SIZE).map(|i| of(place(i % SIZE), place(i / SIZE))).collect();
    let (mut bytes, mut size, mut count) = (Vec::new(), SIZE, 0);
    loop {
        for dot in &level {
            bytes.extend(dot.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
            bytes.push(255);
        }
        count += 1;
        if size == 1 {
            return (bytes, count);
        }
        let half = size / 2;
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let four = [y * size + x, y * size + x + 1, (y + 1) * size + x, (y + 1) * size + x + 1];
                std::array::from_fn(|k| four.iter().map(|n| level[*n][k]).sum::<f32>() / 4.0)
            })
            .collect();
        size = half;
    }
}
