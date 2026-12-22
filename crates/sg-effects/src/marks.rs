//! The larger shapes of light: rings, blades, rays, circles on the ground.

use crate::{draw::*, pool::*};
use bevy::math::{Quat, Vec3};
use sg_shape::{Ink, shade};
use std::f32::consts::{PI, TAU};

/// A little over the ground, so that it never flickers with it.
const FLOOR: f32 = 0.06;

/// Over bright sand light alone only turns white. A line of its deep colour lies below it, and carries it.
fn deep(c: Ink, alpha: f32) -> Ink {
    let most = c[0].max(c[1]).max(c[2]).max(0.01);
    let own = |v: f32| (v / most).max(0.0).powf(1.6) * 0.8;
    [own(c[0]), own(c[1]), own(c[2]), alpha]
}

pub fn mark(m: &Mark, now: f32, to: &mut Brush) {
    if m.age < 0.0 {
        return;
    }
    let t = if m.life > 0.0 { (m.age / m.life).clamp(0.0, 1.0) } else { 0.0 };
    let eye = to.eye;
    // The camera may stand in the middle of a fight: what is about to touch it fades.
    let near = ((m.at.distance(eye) - m.size.min(4.0) * 0.8) * 0.45).clamp(0.0, 1.0);
    let faded = Mark { ink: thin(m.ink, m.ink[3] * near), ..*m };
    let m = if near >= 1.0 { m } else { &faded };
    if m.ink[3] < 0.004 {
        return;
    }
    let c = thin(m.ink, m.ink[3] * (1.0 - t * t));
    let floor = m.at + Vec3::Y * FLOOR;
    let sides = if to.fine { 48 } else { 28 };
    match m.sign {
        Sign::Ring(thick) => {
            let c = thin(m.ink, m.ink[3] * (1.0 - t).powf(1.3));
            hoop(to, m.add, floor, m.size * ease(t), thick * (1.0 - 0.5 * t), sides, c);
        }
        Sign::Disc => {
            let r = m.size * (0.7 + 0.3 * ease(t));
            let c = if m.add { thin(c, c[3] * 0.75) } else { c };
            glow(to.on(m.add), floor, Vec3::X * r, Vec3::Z * r, 20, c);
        }
        Sign::Bubble => bubble(m, c, now, to),
        Sign::Dome => dome(m, c, now, to),
        Sign::Column(high) => column(m, high, t, now, to),
        Sign::Arc { from, sweep, tilt } => arc(m, [from, sweep, tilt], t, c, to),
        Sign::Thrust => {
            let way = ahead(m.turn);
            let head = m.at + way * m.size * ease(t * 1.8);
            let tail = m.at + way * m.size * (t * 1.3 - 0.35).max(0.0);
            let points = [tail, tail.lerp(head, 0.4), tail.lerp(head, 0.8), head];
            ribbon(to.on(m.add), &points, eye, |u| 0.075 * u.sqrt() * (1.0 - u * 0.6), |u| thin(pale(c, 0.2 + u * 0.6), c[3] * u * u));
            let s = 0.2 * (1.0 - t);
            let (right, up) = (to.right * s, to.up * s);
            star(to.on(m.add), head, right, up, pale(c, 0.6));
        }
        Sign::Bolt { to: end } => bolt(m, end, now, c, to),
        Sign::Beam { to: end, wave } => beam(m, end, wave, now, to),
        Sign::Ray { to: end } => {
            // White at first, then its own colour, thinner and thinner.
            let wide = m.size * (1.0 - t).powf(0.6);
            let line = [m.at, m.at.lerp(end, 0.5), end];
            ribbon(to.on(false), &line, eye, |_| wide * 1.9, |_| deep(c, c[3].min(1.0) * 0.55 * (1.0 - t)));
            for (far, much) in [(4.6, 0.045), (2.4, 0.12)] {
                ribbon(to.on(true), &line, eye, |_| wide * far, |_| thin(c, c[3] * much));
            }
            ribbon(to.on(true), &line, eye, |_| wide, |_| pale(c, 0.6 * (1.0 - t)));
        }
        Sign::Trail { by, to: end } => {
            // A bow through all three places.
            let mut points = [m.at; 9];
            for (i, p) in points.iter_mut().enumerate() {
                let u = i as f32 / 8.0;
                *p = m.at * ((1.0 - u) * (1.0 - 2.0 * u)) + by * (4.0 * u * (1.0 - u)) + end * (u * (2.0 * u - 1.0));
            }
            let wide = |u: f32| m.size * (1.0 - u).powf(0.7);
            ribbon(to.on(false), &points, eye, |u| wide(u) * 1.8, |u| deep(c, c[3].min(1.0) * 0.65 * (1.0 - u)));
            ribbon(to.on(m.add), &points, eye, wide, |u| thin(pale(c, 0.5 * (1.0 - u)), c[3] * (1.0 - u) * (1.0 - u)));
        }
        Sign::Rope { to: end, sag } => rope(m, end, sag, c, to),
        Sign::Cracks => cracks(m, floor, t, to),
        Sign::Waves(wide) => {
            for i in 0..3 {
                let u = t * 1.5 - i as f32 * 0.22;
                if !(0.0..1.0).contains(&u) {
                    continue;
                }
                let (r, c) = (m.size * (0.15 + 0.85 * u), thin(m.ink, m.ink[3] * (1.0 - u)));
                let half = if wide > 1.5 { 24 } else { 7 };
                let rows = (0..=half * 2).map(|k| {
                    let side = k as f32 / half as f32 - 1.0;
                    let a = m.turn + wide * side;
                    // All the way round there is no end to fade towards.
                    let edge = if wide > 3.0 { 1.0 } else { 1.0 - side.powi(4) };
                    let p = m.at + ahead(a) * r;
                    [(p - ahead(a) * 0.15, clear(c)), (p, thin(c, c[3] * edge)), (p + ahead(a) * 0.02 + Vec3::Y * 0.05 * u, clear(c))]
                });
                band(to.on(m.add), rows);
            }
        }
        Sign::Jaws => jaws(m, t, to),
        Sign::Melt { with, high } => melt(m, with, high, t, now, to),
    }
}

/// A ring on the ground that never gets thinner than the picture can show: from far away it would break into dots.
fn hoop(to: &mut Brush, add: bool, at: Vec3, r: f32, thick: f32, sides: u32, c: Ink) {
    let least = to.eye.distance(at) * 0.0045 / r.max(0.05);
    let thick = thick.max(least).min(0.9);
    if add {
        ring(to.on(false), at, r, thick, sides, deep(c, c[3].min(1.0) * 0.45));
    }
    ring(to.on(add), at, r, thick, sides, c);
}

/// Almost nothing in the middle, bright at the rim, with a glint that wanders.
fn bubble(m: &Mark, c: Ink, now: f32, to: &mut Brush) {
    // One that lasts for a moment runs outwards, one that is held stands still.
    let size = m.size * if m.life > 0.0 { 0.72 + 0.33 * ease(m.age / m.life) } else { 1.0 };
    let (x, y) = (to.right * size, to.up * size);
    let breath = 1.0 + 0.03 * (now * 3.0 + m.seed as f32).sin();
    let rows = (0..=26).map(|i| {
        let a = i as f32 / 26.0 * TAU;
        let out = (x * a.cos() + y * a.sin()) * breath * (1.0 + 0.012 * (a * 5.0 + now * 4.0).sin());
        let glint = 1.0 + 1.6 * (a - now * 1.3).cos().max(0.0).powi(6);
        let c = thin(shade(c, glint), c[3]);
        [
            (m.at + out * 0.55, clear(c)),
            (m.at + out * 0.9, thin(c, c[3] * 0.08)),
            (m.at + out * 0.985, thin(c, c[3] * 0.55)),
            (m.at + out * 1.015, clear(c)),
        ]
    });
    band(to.on(m.add), rows);
    let spot = m.at + x * -0.42 + y * 0.5;
    blob(to.on(true), spot, x * 0.13 + y * 0.08, y * 0.045, 7, thin(pale(c, 0.8), c[3] * 0.7), clear(c));
}

fn column(m: &Mark, high: f32, t: f32, now: f32, to: &mut Brush) {
    let grown = high * ease(t * 2.5);
    let c = thin(m.ink, m.ink[3] * (1.0 - t).powf(0.7));
    let side = Vec3::new(to.right.x, 0.0, to.right.z).normalize_or(Vec3::X) * m.size * (1.0 - 0.45 * t);
    let rows = (0..=8).map(|i| {
        // Soft at the foot too, or the ground would cut it off in a straight line.
        let u = (i as f32 / 8.0).powi(2);
        let (p, a) = (m.at + Vec3::Y * grown * u, c[3] * (1.0 - u).powf(1.3) * (i as f32 / 3.0).min(1.0));
        [
            (p - side, clear(c)),
            (p - side * 0.35, thin(c, a * 0.35)),
            (p, thin(pale(c, 0.3), a * 0.8)),
            (p + side * 0.35, thin(c, a * 0.35)),
            (p + side, clear(c)),
        ]
    });
    band(to.on(m.add), rows);
    // Two bands wind round it.
    let eye = to.eye;
    for arm in 0..2 {
        let mut points = [Vec3::ZERO; 30];
        for (i, p) in points.iter_mut().enumerate() {
            let u = i as f32 / 29.0;
            let a = u * 7.0 + now * 5.0 + arm as f32 * PI;
            *p = m.at + Vec3::new(a.sin(), 0.0, a.cos()) * m.size * (0.85 - 0.3 * u) + Vec3::Y * grown * u * 0.85;
        }
        ribbon(to.on(m.add), &points, eye, |_| 0.035, |u| thin(pale(c, 0.3), c[3] * (u * PI).sin()));
    }
}

/// The bright edge runs ahead, the light behind it dies.
fn arc(m: &Mark, [from, sweep, tilt]: [f32; 3], t: f32, c: Ink, to: &mut Brush) {
    let lead = ease(t * 1.7);
    let tail = (t * 1.5 - 0.35).clamp(0.0, 1.0);
    if tail >= lead {
        return;
    }
    let q = Quat::from_rotation_y(m.turn) * Quat::from_rotation_z(tilt);
    let steps = if to.fine { 26 } else { 18 };
    for cover in [true, false] {
        if cover && !m.add {
            continue;
        }
        let tone = |c: Ink, alpha: f32| if cover { deep(c, alpha.min(1.0) * 0.6) } else { thin(c, alpha) };
        let rows = (0..=steps).map(|i| {
            let u = i as f32 / steps as f32;
            let a = from + sweep * (tail + (lead - tail) * u);
            let out = q * Vec3::new(a.sin(), 0.0, a.cos()) * m.size;
            // A thin crescent: nothing at the tail, widest shortly before the edge, sharp at the edge itself.
            // A long blade is not a broader one.
            let wide = (0.05 + 0.2 * u).min((0.05 + 0.25 * u) / m.size) * ((1.0 - u) * 7.0 + 0.12).min(1.0);
            let edge = if cover { c } else { pale(c, 0.25 + 0.5 * u) };
            [
                (m.at + out * (1.0 - wide), tone(c, 0.0)),
                (m.at + out * (1.0 - wide * 0.45), tone(c, c[3] * u * u * 0.3)),
                (m.at + out * (1.0 - wide * 0.1), tone(edge, c[3] * u * u)),
                (m.at + out * 1.012, tone(c, 0.0)),
            ]
        });
        band(to.on(cover != m.add), rows);
    }
}

fn bolt(m: &Mark, end: Vec3, now: f32, c: Ink, to: &mut Brush) {
    // Another way every twentieth of a second.
    let mut rand = Rand(m.seed.wrapping_mul(7919).wrapping_add(((now * 20.0) as u32).wrapping_mul(104_729)) | 1);
    rand.one();
    let mut points = [m.at; 14];
    let far = (end - m.at).length();
    for (i, p) in points.iter_mut().enumerate() {
        let u = i as f32 / 13.0;
        *p = m.at.lerp(end, u) + rand.dir() * far * 0.07 * (u * PI).sin().sqrt().max(0.0);
    }
    let eye = to.eye;
    ribbon(to.on(false), &points, eye, |_| m.size * 2.4, |_| deep(c, c[3].min(1.0) * 0.6));
    ribbon(to.on(true), &points, eye, |_| m.size * 3.6, |_| thin(c, c[3] * 0.22));
    ribbon(to.on(true), &points, eye, |u| m.size * (1.1 - 0.5 * u), |_| pale(c, 0.55));
    for _ in 0..3 {
        let from = points[3 + (rand.one() * 9.0) as usize];
        let way = ((end - m.at).normalize_or(Vec3::NEG_Y) + rand.dir()) * far * 0.12;
        let twig = [from, from + way * 0.5 + rand.dir() * far * 0.03, from + way];
        ribbon(to.on(true), &twig, eye, |u| m.size * (0.8 - 0.7 * u), |u| thin(c, c[3] * (1.0 - u)));
    }
}

fn beam(m: &Mark, end: Vec3, wave: f32, now: f32, to: &mut Brush) {
    let way = end - m.at;
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let eye = to.eye;
    let beat = 0.85 + 0.15 * (now * 31.0).sin();
    for strand in 0..3 {
        let phase = strand as f32 * TAU / 3.0;
        let mut points = [Vec3::ZERO; 20];
        for (i, p) in points.iter_mut().enumerate() {
            let u = i as f32 / 19.0;
            let (sin, cos) = (u * 9.0 - now * 9.0 + phase).sin_cos();
            *p = m.at + way * u + (side * sin + Vec3::Y * cos) * wave * (u * PI).sin();
        }
        let width = m.size * if strand == 0 { 1.0 } else { 0.55 };
        ribbon(to.on(m.add), &points, eye, |_| width, |u| thin(pale(m.ink, 0.2), m.ink[3] * (0.75 + 0.25 * (u * 20.0 - now * 16.0).sin())));
    }
    ribbon(to.on(true), &[m.at, m.at + way * 0.5, end], eye, |_| m.size * 3.0 * beat, |_| thin(m.ink, m.ink[3] * 0.3));
    let (right, up) = (to.right * m.size * 4.0 * beat, to.up * m.size * 4.0 * beat);
    blob(to.on(true), end, right, up, 9, thin(pale(m.ink, 0.4), 0.8), clear(m.ink));
    blob(to.on(true), m.at, right * 0.7, up * 0.7, 9, thin(pale(m.ink, 0.6), 0.9), clear(m.ink));
}

fn cracks(m: &Mark, floor: Vec3, t: f32, to: &mut Brush) {
    let mut rand = Rand(m.seed | 1);
    let fade = (1.0 - t).sqrt();
    let grown = m.size * ease(t * 6.0);
    for i in 0..9 {
        let mut a = i as f32 / 9.0 * TAU + rand.both() * 0.25;
        let far = rand.within(0.55, 1.0);
        let mut points = [floor; 6];
        for k in 1..6 {
            a += rand.both() * 0.45;
            points[k] = points[k - 1] + ahead(a) * grown * far / 5.0;
        }
        for (add, wide, c) in [
            (false, 0.1, [0.01, 0.008, 0.012, 0.8 * fade]),
            (true, 0.035f32.max(to.eye.distance(floor) * 0.0022), thin(m.ink, m.ink[3] * fade * fade * fade)),
        ] {
            let rows = (0..6).map(|k| {
                let side = (points[k.max(1)] - points[k.max(1) - 1]).cross(Vec3::Y).normalize_or_zero() * wide * (1.0 - k as f32 / 5.5);
                let up = Vec3::Y * if add { 0.012 } else { 0.0 };
                [(points[k] - side + up, clear(c)), (points[k] + up, c), (points[k] + side + up, clear(c))]
            });
            band(to.on(add), rows);
        }
    }
}

/// A dome of panes: lead lines and faint colours between them, brightest at the rim where one looks along the glass.
fn dome(m: &Mark, c: Ink, now: f32, to: &mut Brush) {
    const SIDES: usize = 16;
    const ROWS: usize = 4;
    let eye = to.eye;
    let at = |row: usize, side: usize| {
        // Every second row is turned by half a pane.
        let a = (side as f32 + 0.5 * (row % 2) as f32) / SIDES as f32 * TAU + now * 0.05;
        let up = row as f32 / ROWS as f32 * PI * 0.5;
        ahead(a) * up.cos() + Vec3::Y * up.sin() * 0.72
    };
    let place = |d: Vec3| m.at + d * m.size;
    for row in 0..ROWS {
        for side in 0..SIDES {
            let turned = usize::from(row % 2 == 1);
            let (a, b) = (at(row, side), at(row, side + 1));
            let (d, e) = (at(row + 1, side + turned), at(row + 1, side + turned + 1));
            let first = at(row + 1, side);
            for (nr, p) in [[a, b, d], [b, e, d]].into_iter().enumerate() {
                let mid = (p[0] + p[1] + p[2]) / 3.0;
                let edge = 1.0 - mid.normalize_or(Vec3::Y).dot((eye - place(mid)).normalize_or(Vec3::Y)).abs();
                let nr = row * 31 + side * 2 + nr;
                let glint = 0.6 + 0.4 * (now * 1.7 + nr as f32 * 1.9).sin();
                let tint = match nr % 5 {
                    0 => [c[0] * 0.7, c[1] * 1.2, c[2] * 1.1],
                    1 => [c[0] * 1.5, c[1] * 1.1, c[2]],
                    _ => [c[0], c[1], c[2]],
                };
                let alpha = c[3] * (0.07 + 0.4 * edge * edge) * glint;
                tri(to.on(true), p.map(place), [[tint[0], tint[1], tint[2], alpha]; 3]);
            }
            let lead = thin(pale(c, 0.3), c[3] * 0.55);
            for (p, q) in [(a, b), (a, d), (a, first)] {
                if p.distance_squared(q) < 0.4 {
                    ribbon(to.on(true), &[place(p), place(q)], eye, |_| 0.045, |_| lead);
                }
            }
        }
    }
    ring(to.on(true), m.at + Vec3::Y * FLOOR, m.size, 0.08, SIDES as u32 * 2, c);
}

/// Hangs through between its ends; drawn as a dark line with a light back.
fn rope(m: &Mark, end: Vec3, sag: f32, c: Ink, to: &mut Brush) {
    let mut points = [Vec3::ZERO; 13];
    for (i, p) in points.iter_mut().enumerate() {
        let u = i as f32 / 12.0;
        *p = m.at.lerp(end, u) - Vec3::Y * sag * 4.0 * u * (1.0 - u);
    }
    let eye = to.eye;
    for (back, wide, by) in [(0.0, 1.0, 0.55), (0.3, 0.5, 1.5)] {
        let rows = (0..13).map(|i| {
            let p = points[i];
            let along = points[(i + 1).min(12)] - points[i.saturating_sub(1)];
            let side = along.cross(eye - p).normalize_or(Vec3::X) * m.size * wide;
            let (p, c) = (p + Vec3::Y * back * m.size, thin(shade(c, by), c[3]));
            [(p - side, c), (p + side, c)]
        });
        band(to.on(m.add), rows);
    }
}

/// Teeth from both sides that meet in the middle of the time.
fn jaws(m: &Mark, t: f32, to: &mut Brush) {
    let open = (1.0 - ease(t * 2.6)).max(0.0);
    let c = thin(m.ink, m.ink[3] * ((1.0 - t) * 3.0).min(1.0));
    let (way, side) = (ahead(m.turn), ahead(m.turn + PI / 2.0));
    for up in [1.0f32, -1.0] {
        for i in 0..7 {
            let a = (i as f32 / 6.0 - 0.5) * 2.4;
            let foot = m.at + (way * a.cos() + side * a.sin()) * m.size * 0.8 + Vec3::Y * up * m.size * (0.12 + 0.75 * open);
            let tip = foot - Vec3::Y * up * m.size * 0.5;
            let along = side * a.cos() - way * a.sin();
            let (l, r) = (foot - along * m.size * 0.15, foot + along * m.size * 0.15);
            tri(to.on(false), [l, r, tip], [shade(c, 0.75), c, shade(c, 1.25)]);
        }
    }
}

/// Two ribbons that wind upwards round each other, nearer and nearer, until one colour is left.
fn melt(m: &Mark, with: Ink, high: f32, t: f32, now: f32, to: &mut Brush) {
    let eye = to.eye;
    let near = 1.0 - ease(t * 1.2);
    let both = mix(m.ink, with, 0.5);
    let fade = m.ink[3] * (t * 6.0).min(1.0) * ((1.0 - t) * 3.0).min(1.0);
    for (arm, own) in [m.ink, with].into_iter().enumerate() {
        let c = mix(own, both, t);
        let mut points = [Vec3::ZERO; 26];
        for (i, p) in points.iter_mut().enumerate() {
            let u = i as f32 / 25.0;
            let a = u * 6.5 - now * 7.0 + arm as f32 * PI;
            let r = m.size * (0.12 + 0.88 * near) * (0.5 + 0.5 * (u * PI).sin());
            *p = m.at + ahead(a) * r + Vec3::Y * (0.15 + u * high);
        }
        ribbon(to.on(true), &points, eye, |u| 0.34 * m.size * (u * PI).sin().max(0.0), |_| thin(c, fade * 0.35));
        ribbon(to.on(true), &points, eye, |u| 0.12 * m.size * (u * PI).sin().max(0.0), |_| thin(pale(c, 0.35), fade));
    }
}
