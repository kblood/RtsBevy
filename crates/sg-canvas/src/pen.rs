//! Icons are drawn with a few round and cornered shapes on a finer grid, then made small: that gives them soft inner edges, light
//! from the upper left and one dark outline, all in the same manner.

use crate::Picture;

/// Dots of an icon, and finer dots for each of them.
pub const SIDE: usize = 20;
const FINE: usize = 5;
const WIDE: usize = SIDE * FINE;

pub struct Pen {
    dots: Vec<Option<[f32; 3]>>,
}
type P = (f32, f32);

impl Pen {
    pub fn new() -> Pen {
        Pen { dots: vec![None; WIDE * WIDE] }
    }
    fn fill(&mut self, low: P, high: P, colour: Option<u32>, inside: impl Fn(f32, f32) -> bool) {
        let edge = |v: f32| ((v * FINE as f32) as i32).clamp(0, WIDE as i32 - 1) as usize;
        for y in edge(low.1)..=edge(high.1) {
            for x in edge(low.0)..=edge(high.0) {
                let (px, py) = ((x as f32 + 0.5) / FINE as f32, (y as f32 + 0.5) / FINE as f32);
                if inside(px, py) {
                    let across = (px - low.0) / (high.0 - low.0).max(0.01) + (py - low.1) / (high.1 - low.1).max(0.01);
                    let light = 1.22 - 0.24 * across;
                    self.dots[y * WIDE + x] = colour.map(|c| {
                        let one = |shift: u32| ((c >> shift & 255) as f32 * light).min(255.0);
                        [one(16), one(8), one(0)]
                    });
                }
            }
        }
    }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) -> &mut Pen {
        self.fill((x - rx, y - ry), (x + rx, y + ry), Some(c), |px, py| ((px - x) / rx).powi(2) + ((py - y) / ry).powi(2) <= 1.0);
        self
    }
    /// Takes a round piece out again.
    pub fn hole(&mut self, x: f32, y: f32, rx: f32, ry: f32) -> &mut Pen {
        self.fill((x - rx, y - ry), (x + rx, y + ry), None, |px, py| ((px - x) / rx).powi(2) + ((py - y) / ry).powi(2) <= 1.0);
        self
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, thick: f32, c: u32) -> &mut Pen {
        self.fill((x - r, y - r), (x + r, y + r), Some(c), |px, py| {
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            d <= r && d >= r - thick
        });
        self
    }
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: u32) -> &mut Pen {
        self.fill((x0, y0), (x1, y1), Some(c), |px, py| px >= x0 && px <= x1 && py >= y0 && py <= y1);
        self
    }
    /// A line with round ends.
    pub fn line(&mut self, from: P, to: P, thick: f32, c: u32) -> &mut Pen {
        let r = thick / 2.0;
        let low = (from.0.min(to.0) - r, from.1.min(to.1) - r);
        let high = (from.0.max(to.0) + r, from.1.max(to.1) + r);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dy * dy).max(0.0001);
        self.fill(low, high, Some(c), |px, py| {
            let t = (((px - from.0) * dx + (py - from.1) * dy) / long).clamp(0.0, 1.0);
            (px - from.0 - dx * t).powi(2) + (py - from.1 - dy * t).powi(2) <= r * r
        });
        self
    }
    pub fn way(&mut self, points: &[P], thick: f32, c: u32) -> &mut Pen {
        for two in points.windows(2) {
            self.line(two[0], two[1], thick, c);
        }
        self
    }
    pub fn poly(&mut self, points: &[P], c: u32) -> &mut Pen {
        let low = points.iter().fold((99.0f32, 99.0f32), |a, p| (a.0.min(p.0), a.1.min(p.1)));
        let high = points.iter().fold((0.0f32, 0.0f32), |a, p| (a.0.max(p.0), a.1.max(p.1)));
        self.fill(low, high, Some(c), |px, py| {
            let mut inside = false;
            for i in 0..points.len() {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            inside
        });
        self
    }

    // ---- things that come up again and again ----
    pub fn flame(&mut self, x: f32, base: f32, s: f32, outer: u32, inner: u32) -> &mut Pen {
        let shape = |k: f32| {
            [(0.0, -2.2), (0.55, -1.35), (1.0, -0.95), (0.95, -0.35), (0.5, 0.0), (-0.5, 0.0), (-0.95, -0.35), (-0.85, -1.05), (-0.4, -1.3)]
                .map(|(a, b)| (x + a * s * k, base + b * s * k))
        };
        self.poly(&shape(1.0), outer).poly(&shape(0.55), inner)
    }
    pub fn skull(&mut self, x: f32, y: f32, s: f32, c: u32) -> &mut Pen {
        self.oval(x, y, s, s * 0.88, c).rect(x - s * 0.55, y + s * 0.5, x + s * 0.55, y + s * 1.25, c);
        self.oval(x - s * 0.42, y + s * 0.1, s * 0.26, s * 0.3, 0x24161c).oval(x + s * 0.42, y + s * 0.1, s * 0.26, s * 0.3, 0x24161c);
        self.line((x - s * 0.2, y + s * 0.95), (x - s * 0.2, y + s * 1.2), 0.5, 0x4a3a34);
        self.line((x + s * 0.2, y + s * 0.95), (x + s * 0.2, y + s * 1.2), 0.5, 0x4a3a34)
    }
    pub fn shield(&mut self, x: f32, y: f32, s: f32, edge: u32, face: u32) -> &mut Pen {
        let shape = |k: f32| {
            [(-0.85, -1.0), (0.0, -1.15), (0.85, -1.0), (0.85, 0.15), (0.5, 0.8), (0.0, 1.2), (-0.5, 0.8), (-0.85, 0.15)]
                .map(|(a, b)| (x + a * s * k, y + b * s * k))
        };
        self.poly(&shape(1.0), edge).poly(&shape(0.72), face)
    }
    pub fn sword(&mut self, hilt: P, tip: P, c: u32) -> &mut Pen {
        let (dx, dy) = (tip.0 - hilt.0, tip.1 - hilt.1);
        let at = |t: f32| (hilt.0 + dx * t, hilt.1 + dy * t);
        let side = |t: f32, by: f32| (hilt.0 + dx * t - dy * by, hilt.1 + dy * t + dx * by);
        self.line(at(0.22), tip, 1.9, c).line(hilt, at(0.2), 1.7, 0x7a4a26);
        self.line(side(0.24, -0.16), side(0.24, 0.16), 1.5, 0xd8a03c)
    }
    pub fn star(&mut self, x: f32, y: f32, r: f32, c: u32) -> &mut Pen {
        let points: Vec<P> = (0..10)
            .map(|i| {
                let a = i as f32 * std::f32::consts::PI / 5.0;
                let r = if i % 2 == 0 { r } else { r * 0.45 };
                (x + a.sin() * r, y - a.cos() * r)
            })
            .collect();
        self.poly(&points, c)
    }
    pub fn eye(&mut self, x: f32, y: f32, s: f32, iris: u32) -> &mut Pen {
        self.poly(
            &[
                (x - s, y),
                (x - s * 0.5, y - s * 0.55),
                (x + s * 0.5, y - s * 0.55),
                (x + s, y),
                (x + s * 0.5, y + s * 0.55),
                (x - s * 0.5, y + s * 0.55),
            ],
            0xf4ead2,
        );
        self.oval(x, y, s * 0.46, s * 0.5, iris).oval(x, y, s * 0.2, s * 0.24, 0x180e14).oval(
            x - s * 0.16,
            y - s * 0.18,
            s * 0.1,
            s * 0.1,
            0xffffff,
        )
    }
    /// Two dots that look at you.
    pub fn eyes(&mut self, x: f32, y: f32, apart: f32, r: f32, c: u32) -> &mut Pen {
        self.oval(x - apart, y, r, r, c).oval(x + apart, y, r, r, c);
        self.oval(x - apart + 0.2, y + 0.2, r * 0.45, r * 0.5, 0x160c10).oval(x + apart + 0.2, y + 0.2, r * 0.45, r * 0.5, 0x160c10)
    }
    pub fn coin(&mut self, x: f32, y: f32, r: f32) -> &mut Pen {
        self.oval(x, y, r, r, 0xd08c22).oval(x, y, r * 0.74, r * 0.74, 0xffcf4e).rect(
            x - r * 0.14,
            y - r * 0.4,
            x + r * 0.14,
            y + r * 0.4,
            0xb87416,
        )
    }
    /// Helmet of a hero, seen from the front.
    pub fn helmet(&mut self, x: f32, y: f32, s: f32, c: u32, plume: u32) -> &mut Pen {
        self.line((x, y - s * 0.9), (x + s * 0.5, y - s * 1.5), s * 0.5, plume);
        self.poly(
            &[
                (x - s, y + s),
                (x - s, y - s * 0.3),
                (x - s * 0.5, y - s),
                (x + s * 0.5, y - s),
                (x + s, y - s * 0.3),
                (x + s, y + s),
                (x, y + s * 1.25),
            ],
            c,
        );
        self.rect(x - s * 0.7, y - s * 0.15, x + s * 0.7, y + s * 0.15, 0x1c1418).rect(
            x - s * 0.12,
            y - s * 0.15,
            x + s * 0.12,
            y + s,
            0x1c1418,
        )
    }

    /// The small picture: full or empty dots only, and a dark line round the whole.
    pub fn done(&self) -> Picture {
        let mut out = Picture::new(SIDE, SIDE);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let (mut sum, mut n) = ([0.0f32; 3], 0.0f32);
                for j in 0..FINE {
                    for i in 0..FINE {
                        if let Some(d) = self.dots[(y * FINE + j) * WIDE + x * FINE + i] {
                            n += 1.0;
                            (0..3).for_each(|k| sum[k] += d[k]);
                        }
                    }
                }
                if n >= (FINE * FINE) as f32 * 0.42 {
                    out.set(x as i32, y as i32, [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, 255]);
                }
            }
        }
        let shape: Vec<bool> = out.dots.chunks_exact(4).map(|d| d[3] > 0).collect();
        let full = |x: i32, y: i32| x >= 0 && y >= 0 && x < SIDE as i32 && y < SIDE as i32 && shape[y as usize * SIDE + x as usize];
        for y in 0..SIDE as i32 {
            for x in 0..SIDE as i32 {
                if !full(x, y) && (full(x - 1, y) || full(x + 1, y) || full(x, y - 1) || full(x, y + 1)) {
                    out.set(x, y, [22, 12, 14, 255]);
                }
            }
        }
        out
    }
}
