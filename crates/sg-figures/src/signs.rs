//! What hangs over a head and looks at the player: bars, rank marks, ailments. Painted from flat pieces, later ones on top. No engine.

use crate::marks::{band, push};
use bevy::math::Vec3;
use sg_shape::{Ink, Shape, alpha, ink};
use sg_view::c::Affliction;
use std::f32::consts::TAU;

/// Paints on a plane that faces the camera. `one` is the length of a unit of the drawings below in metres.
pub struct Pen<'a> {
    pub s: &'a mut Shape,
    pub at: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub one: f32,
}
impl Pen<'_> {
    fn p(&self, x: f32, y: f32) -> Vec3 {
        self.at + (self.right * x + self.up * y) * self.one
    }
    /// A pen somewhere else, with another size.
    fn moved(&mut self, x: f32, y: f32, by: f32) -> Pen<'_> {
        let at = self.p(x, y);
        Pen { at, right: self.right, up: self.up, one: self.one * by, s: &mut *self.s }
    }
    fn bar(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Ink) {
        let p = [self.p(x0, y0), self.p(x1, y0), self.p(x1, y1), self.p(x0, y1)];
        band(self.s, p, [c; 4]);
    }
    /// Lighter above than below.
    fn shaded(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Ink) {
        let p = [self.p(x0, y0), self.p(x1, y0), self.p(x1, y1), self.p(x0, y1)];
        let low = [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6, c[3]];
        band(self.s, p, [low, low, c, c]);
    }
    fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: Ink) {
        let round = std::array::from_fn::<_, 10, _>(|i| {
            let a = i as f32 / 10.0 * TAU;
            (x + rx * a.cos(), y + ry * a.sin())
        });
        self.many(&round, c);
    }
    /// Corners of a shape without dents.
    fn many(&mut self, corners: &[(f32, f32)], c: Ink) {
        let first = self.s.places.len() as u32;
        for (x, y) in corners {
            let p = self.p(*x, *y);
            push(self.s, p, c);
        }
        for i in 2..corners.len() as u32 {
            self.s.corners.extend([first, first + i - 1, first + i]);
        }
    }
    /// A stroke from one place to another.
    fn stroke(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, c: Ink) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = wide * 0.5 / (dx * dx + dy * dy).sqrt().max(1e-4);
        let (nx, ny) = (-dy * k, dx * k);
        self.many(&[(a.0 + nx, a.1 + ny), (a.0 - nx, a.1 - ny), (b.0 - nx, b.1 - ny), (b.0 + nx, b.1 + ny)], c);
    }
}

const NIGHT: u32 = 0x0B0E16;

pub struct Health {
    /// 0 to 1.
    pub hp: f32,
    /// So many parts it is divided into.
    pub parts: u32,
    pub shield: Option<f32>,
    pub energy: Option<f32>,
    pub owner: Ink,
}
/// Middle of the lower edge at 0, `half` wide to each side. Returns how high it is.
pub fn health(pen: &mut Pen, half: f32, h: &Health) -> f32 {
    let top = 0.14 + if h.shield.is_some() { 0.085 } else { 0.0 };
    let low = if h.energy.is_some() { -0.075 } else { -0.02 };
    pen.bar(-half - 0.035, low - 0.035, half + 0.035, top + 0.035, alpha(h.owner, 0.9));
    pen.bar(-half - 0.015, low - 0.015, half + 0.015, top + 0.015, alpha(ink(NIGHT), 0.95));
    let hp = h.hp.clamp(0.0, 1.0);
    let c = match hp {
        _ if hp > 0.6 => ink(0x5FD85A),
        _ if hp > 0.3 => ink(0xF5B52E),
        _ => ink(0xF0452F),
    };
    let end = |share: f32| -half + 2.0 * half * share.clamp(0.0, 1.0);
    pen.shaded(-half, 0.0, end(hp), 0.13, c);
    for i in 1..h.parts {
        let x = end(i as f32 / h.parts as f32);
        if x < end(hp) {
            pen.bar(x - 0.012, 0.03, x + 0.012, 0.13, alpha(ink(NIGHT), 0.6));
        }
    }
    if let Some(shield) = h.shield {
        pen.shaded(-half, 0.15, end(shield), 0.22, ink(0x6FC4FF));
    }
    if let Some(energy) = h.energy {
        pen.bar(-half, -0.07, end(energy), -0.02, ink(0xC07BFF));
    }
    top + 0.035
}

/// Something that takes its time: building, making, folding.
pub fn work(pen: &mut Pen, y: f32, half: f32, share: f32, c: Ink) -> f32 {
    pen.bar(-half - 0.03, y, half + 0.03, y + 0.13, alpha(ink(NIGHT), 0.88));
    pen.shaded(-half, y + 0.03, -half + 2.0 * half * share.clamp(0.0, 1.0), y + 0.1, c);
    y + 0.15
}

/// Eggs of a pool: each fills up; ripe ones, which wait for the sea, nod.
pub fn eggs(pen: &mut Pen, y: f32, ripe: &[f32], t: f32) -> f32 {
    let step = 0.27;
    let left = -(ripe.len().saturating_sub(1) as f32) * step * 0.5;
    for (i, share) in ripe.iter().enumerate() {
        let x = left + i as f32 * step;
        let full = *share >= 1.0;
        let up = if full { y + 0.17 + 0.03 * (t * 5.0 + i as f32).sin().abs() } else { y + 0.17 };
        pen.oval(x, up, 0.125, 0.155, ink(NIGHT));
        pen.oval(x, up, 0.1, 0.13, ink(0x4B2F7A));
        let r = share.clamp(0.0, 1.0);
        pen.oval(x, up - 0.13 * (1.0 - r), 0.1 * r, 0.13 * r, ink(if full { 0x9CFFF2 } else { 0xFF7D6B }));
    }
    y + 0.38
}

/// Places in a transport, taken and free.
pub fn seats(pen: &mut Pen, y: f32, taken: u32, all: u32) -> f32 {
    let all = all.clamp(1, 12);
    let step = 0.17;
    let left = (all - 1) as f32 * step * -0.5;
    for i in 0..all {
        let x = left + i as f32 * step;
        pen.bar(x - 0.07, y, x + 0.07, y + 0.14, alpha(ink(NIGHT), 0.9));
        pen.bar(x - 0.05, y + 0.02, x + 0.05, y + 0.12, if i < taken { ink(0xFFE7A0) } else { ink(0x39414F) });
    }
    y + 0.18
}

/// Grown: one hook, Elder: two and a pearl. Left of the bar.
pub fn age(pen: &mut Pen, half: f32, age: u8) {
    let x = -half - 0.2;
    for (wide, c) in [(0.1, ink(NIGHT)), (0.055, ink(0x8CFFF1))] {
        for i in 0..age.min(2) {
            let y = 0.02 + f32::from(i) * 0.12;
            pen.stroke((x - 0.1, y), (x, y + 0.08), wide, c);
            pen.stroke((x, y + 0.08), (x + 0.1, y), wide, c);
        }
    }
    if age > 1 {
        pen.oval(x, 0.33, 0.065, 0.065, ink(NIGHT));
        pen.oval(x, 0.33, 0.045, 0.045, ink(0xFFFFFF));
    }
}

/// Small pictures side by side, their feet at `y`.
pub fn ailments(pen: &mut Pen, y: f32, which: &[Affliction], t: f32) {
    let step = 0.4;
    let left = -(which.len().saturating_sub(1) as f32) * step * 0.5;
    for (i, a) in which.iter().enumerate() {
        ailment(&mut pen.moved(left + i as f32 * step, y + 0.2, 1.0), *a, t);
    }
}
fn ailment(pen: &mut Pen, a: Affliction, t: f32) {
    use Affliction::{Blinded, Burning, Domed, Held, Mending, Overtime, Poisoned, Revealed, Slowed, Stunned};
    if a == Stunned {
        // Stars go round.
        for i in 0..3 {
            let turn = t * 4.0 + i as f32 * TAU / 3.0;
            let (x, y, r) = (turn.cos() * 0.26, turn.sin() * 0.09, 0.075);
            pen.many(&[(x - r, y), (x, y - r * 0.4), (x + r, y), (x, y + r * 0.4)], ink(0xFFE24A));
            pen.many(&[(x, y - r), (x + r * 0.4, y), (x, y + r), (x - r * 0.4, y)], ink(0xFFF3A8));
        }
        return;
    }
    let rim = match a {
        Mending | Domed => 0x2F8F5B,
        Overtime => 0xC97A12,
        Revealed => 0xC9B23A,
        _ => 0x8E2F3E,
    };
    pen.oval(0.0, 0.0, 0.18, 0.18, ink(NIGHT));
    pen.oval(0.0, 0.0, 0.16, 0.16, ink(rim));
    pen.oval(0.0, 0.0, 0.13, 0.13, ink(0x1B2130));
    let white = ink(0xF4F1EA);
    match a {
        Slowed => {
            // An arrow that points down.
            pen.stroke((-0.07, 0.03), (0.0, -0.06), 0.04, ink(0x8FD0FF));
            pen.stroke((0.0, -0.06), (0.07, 0.03), 0.04, ink(0x8FD0FF));
            pen.stroke((0.0, 0.09), (0.0, -0.04), 0.035, ink(0x8FD0FF));
        }
        Held => {
            pen.stroke((-0.05, 0.0), (-0.05, 0.07), 0.03, white);
            pen.stroke((0.05, 0.0), (0.05, 0.07), 0.03, white);
            pen.stroke((-0.06, 0.075), (0.06, 0.075), 0.03, white);
            pen.bar(-0.08, -0.09, 0.08, 0.015, white);
        }
        Burning => {
            let lick = 0.015 * (t * 14.0).sin();
            pen.many(&[(0.0, -0.1), (0.075, -0.045), (0.05, 0.03), (lick, 0.12), (-0.05, 0.03), (-0.075, -0.045)], ink(0xFF7A1E));
            pen.many(&[(0.0, -0.09), (0.04, -0.05), (lick, 0.035), (-0.04, -0.05)], ink(0xFFE27A));
        }
        Poisoned => {
            pen.many(&[(0.0, -0.095), (0.06, -0.065), (0.07, -0.01), (0.0, 0.11), (-0.07, -0.01), (-0.06, -0.065)], ink(0x8EE04A));
            pen.oval(-0.02, -0.03, 0.02, 0.025, ink(0xE6FFC0));
        }
        Blinded | Revealed => {
            pen.many(&[(-0.11, 0.0), (-0.04, -0.055), (0.04, -0.055), (0.11, 0.0), (0.04, 0.055), (-0.04, 0.055)], white);
            pen.oval(0.0, 0.0, 0.035, 0.04, ink(NIGHT));
            if a == Blinded {
                pen.stroke((-0.1, -0.09), (0.1, 0.09), 0.035, ink(0xFF5A48));
            }
        }
        Overtime => {
            for x in [-0.05, 0.03] {
                pen.stroke((x - 0.03, 0.07), (x + 0.04, 0.0), 0.035, ink(0xFFD27A));
                pen.stroke((x + 0.04, 0.0), (x - 0.03, -0.07), 0.035, ink(0xFFD27A));
            }
        }
        Domed => {
            pen.many(&[(-0.09, -0.05), (0.09, -0.05), (0.08, 0.03), (0.0, 0.09), (-0.08, 0.03)], ink(0x7DBBFF));
        }
        Mending => {
            pen.bar(-0.03, -0.09, 0.03, 0.09, ink(0x7DFF9A));
            pen.bar(-0.09, -0.03, 0.09, 0.03, ink(0x7DFF9A));
        }
        Stunned => {}
    }
}

/// Four arrows round one that lies there and can be started again.
pub fn restart(pen: &mut Pen, share: f32, t: f32) {
    let y = 0.02 * (t * 5.0).sin();
    work(pen, y, 0.55, share, ink(0xFFB43A));
    pen.stroke((-0.12, y + 0.24), (0.0, y + 0.36), 0.05, ink(0xFFD27A));
    pen.stroke((0.0, y + 0.36), (0.12, y + 0.24), 0.05, ink(0xFFD27A));
}
