//! The name of the game: "Salt" grown out of crystal, "Glow" blown out of shining gas, and between them a rope's end of sand and brass.
//! Each letter is a few strokes that grow thicker and thinner; worked out once for each width.

use crate::look::grain;
use sg_canvas::{Canvas, Ink};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stuff {
    Salt,
    Brass,
    Glow,
}
#[derive(Clone, Debug, Default)]
pub struct Logo {
    wanted: i32,
    /// Of the letters, without glow and shadow.
    pub high: i32,
    dots: Vec<(i16, i16, Ink)>,
    /// The light round the second word: it breathes.
    halo: Vec<(i16, i16, u8)>,
}
/// Room for the halo.
const ROOM: i32 = 16;

/// x, y and half the thickness. The high letters go from 0 to 1.
type Point = (f32, f32, f32);

fn bow(mid: (f32, f32), size: (f32, f32), turn: (f32, f32), thick: (f32, f32, f32)) -> Vec<Point> {
    (0..=24)
        .map(|i| {
            let part = i as f32 / 24.0;
            let a = (turn.0 + (turn.1 - turn.0) * part).to_radians();
            let t =
                if part < 0.5 { thick.0 + (thick.1 - thick.0) * 2.0 * part } else { thick.1 + (thick.2 - thick.1) * (2.0 * part - 1.0) };
            (mid.0 + size.0 * a.cos(), mid.1 + size.1 * a.sin(), t)
        })
        .collect()
}
/// A soft way through all the points.
fn soft(points: &[Point]) -> Vec<Point> {
    let at = |i: i32| points[i.clamp(0, points.len() as i32 - 1) as usize];
    let mut out = Vec::new();
    for i in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for n in 0..5 {
            let t = n as f32 / 5.0;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1), f(a.2, b.2, c.2, d.2)));
        }
    }
    out.extend(points.last());
    out
}
/// How wide a letter is, and its strokes.
fn letter(c: char) -> (f32, Vec<Vec<Point>>) {
    match c {
        'S' => (
            0.72,
            vec![soft(&[
                (0.60, 0.22, 0.05),
                (0.50, 0.09, 0.085),
                (0.32, 0.06, 0.10),
                (0.16, 0.13, 0.115),
                (0.13, 0.29, 0.12),
                (0.24, 0.42, 0.125),
                (0.42, 0.53, 0.13),
                (0.54, 0.65, 0.12),
                (0.54, 0.81, 0.115),
                (0.41, 0.93, 0.10),
                (0.22, 0.93, 0.085),
                (0.07, 0.78, 0.045),
            ])],
        ),
        'a' => (
            0.71,
            vec![
                bow((0.29, 0.69), (0.195, 0.235), (20.0, 380.0), (0.095, 0.105, 0.095)),
                soft(&[(0.53, 0.43, 0.07), (0.525, 0.65, 0.10), (0.54, 0.86, 0.095), (0.66, 0.93, 0.03)]),
            ],
        ),
        'l' => (0.36, vec![soft(&[(0.15, 0.0, 0.07), (0.16, 0.40, 0.10), (0.155, 0.80, 0.105), (0.20, 0.93, 0.085), (0.32, 0.92, 0.03)])]),
        't' => (
            0.56,
            vec![
                soft(&[(0.24, 0.14, 0.05), (0.24, 0.40, 0.10), (0.23, 0.76, 0.105), (0.31, 0.93, 0.09), (0.48, 0.89, 0.03)]),
                vec![(0.02, 0.43, 0.04), (0.25, 0.41, 0.075), (0.48, 0.38, 0.04)],
            ],
        ),
        '&' => (
            0.80,
            vec![soft(&[
                (0.72, 0.95, 0.05),
                (0.50, 0.68, 0.085),
                (0.26, 0.36, 0.085),
                (0.21, 0.17, 0.075),
                (0.34, 0.06, 0.07),
                (0.47, 0.16, 0.075),
                (0.40, 0.33, 0.08),
                (0.20, 0.50, 0.085),
                (0.08, 0.72, 0.09),
                (0.17, 0.91, 0.09),
                (0.38, 0.93, 0.08),
                (0.56, 0.78, 0.07),
                (0.66, 0.56, 0.04),
            ])],
        ),
        'G' => (
            1.02,
            vec![
                bow((0.50, 0.50), (0.39, 0.43), (-38.0, -318.0), (0.05, 0.12, 0.10)),
                vec![(0.80, 0.80, 0.10), (0.82, 0.60, 0.10)],
                vec![(0.54, 0.59, 0.04), (0.80, 0.575, 0.075), (0.93, 0.58, 0.04)],
            ],
        ),
        'o' => (0.71, vec![bow((0.33, 0.69), (0.225, 0.245), (0.0, 360.0), (0.105, 0.105, 0.105))]),
        'w' => (
            0.98,
            vec![soft(&[
                (0.07, 0.43, 0.06),
                (0.13, 0.66, 0.10),
                (0.25, 0.92, 0.09),
                (0.38, 0.78, 0.08),
                (0.46, 0.52, 0.075),
                (0.55, 0.78, 0.085),
                (0.67, 0.92, 0.09),
                (0.80, 0.68, 0.09),
                (0.86, 0.43, 0.05),
            ])],
        ),
        _ => (0.24, Vec::new()),
    }
}

impl Logo {
    /// `wide`: of the letters. The left upper corner of the S comes to `x`, `y`. `breath`: 0 to 1, how bright the gas shines.
    pub fn draw(&mut self, c: &mut Canvas, x: i32, y: i32, wide: i32, breath: f32) {
        if self.wanted != wide {
            *self = Logo::make(wide);
        }
        let light = 0.55 + 0.45 * breath;
        for (dx, dy, cover) in &self.halo {
            c.dot(x + i32::from(*dx), y + i32::from(*dy), [116, 255, 232, (f32::from(*cover) * light) as u8]);
        }
        for (dx, dy, ink) in &self.dots {
            c.dot(x + i32::from(*dx), y + i32::from(*dy), *ink);
        }
    }

    fn make(wide: i32) -> Logo {
        // Each a little out of line, as things stand on a beach.
        let lines = [0.0, 0.01, -0.01, 0.015, 0.0, 0.03, 0.0, 0.0, -0.01, 0.015, 0.0];
        let (mut strokes, mut pen): (Vec<([Point; 2], Stuff)>, f32) = (Vec::new(), 0.0);
        for (nr, (c, off)) in "Salt & Glow".chars().zip(lines).enumerate() {
            let (own, parts) = letter(c);
            let stuff = match nr {
                0..4 => Stuff::Salt,
                4..7 => Stuff::Brass,
                _ => Stuff::Glow,
            };
            for part in parts {
                strokes.extend(part.windows(2).map(|p| ([p[0], p[1]].map(|(x, y, t)| (x + pen, y + off, t)), stuff)));
            }
            pen += own;
        }
        let k = wide as f32 / pen;
        let (w, h) = (wide + 2 * ROOM, (1.04 * k) as i32 + 2 * ROOM + 4);
        let place = |i: i32| ((i - ROOM) as f32 + 0.5) / k;
        // Dots to the edge of the nearest stroke, below 0 inside.
        let mut field = Vec::with_capacity((w * h) as usize);
        for j in 0..h {
            for i in 0..w {
                let (x, y) = (place(i), place(j));
                let near = strokes.iter().fold((9.0f32, Stuff::Salt), |least, ([a, b], stuff)| {
                    // Far to the side: not worth a root.
                    if (a.0 - x).abs() - 0.5 > least.0 {
                        return least;
                    }
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy + 1e-9)).clamp(0.0, 1.0);
                    let d = (x - a.0 - dx * t).hypot(y - a.1 - dy * t) - (a.2 + (b.2 - a.2) * t);
                    if d < least.0 { (d, *stuff) } else { least }
                });
                field.push((near.0 * k, near.1));
            }
        }
        let at = |i: i32, j: i32| field[(j.clamp(0, h - 1) * w + i.clamp(0, w - 1)) as usize];
        let depth = ((k * 0.07).round() as i32).max(2);
        let bevel = (k * 0.05).max(1.8);
        let (mut dots, mut halo) = (Vec::new(), Vec::new());
        for j in 0..h {
            for i in 0..w {
                let (d, stuff) = at(i, j);
                let under = (1..=depth).map(|n| at(i, j - n).0).fold(9.0, f32::min);
                let v = place(j).clamp(0.0, 1.0);
                let slope = ((at(i + 1, j).0 - at(i - 1, j).0) * 0.275, (at(i, j + 1).0 - at(i, j - 1).0) * 0.415);
                let ink: Ink = if d < 0.2 {
                    let rough = grain(i, j, 4) as f32 / 255.0 - 0.5;
                    let edge = (1.0 + (d - 0.2) / bevel).clamp(0.0, 1.0).sqrt();
                    let [r, g, b] = match stuff {
                        Stuff::Salt => crystal(i as f32 / k, j as f32 / k, v, (slope.0 + slope.1) * edge, rough),
                        Stuff::Brass => {
                            let l = -(slope.0 + slope.1) * 70.0 * edge + rough * 10.0 - 40.0 * v;
                            [236.0 + l, 188.0 + l, 104.0 + l]
                        }
                        Stuff::Glow => {
                            // White in the middle of the tube, deep teal at its wall.
                            let core = (1.0 - edge).powf(0.8);
                            let l = rough * 6.0 - (slope.0 + slope.1) * 26.0 * edge;
                            [40.0 + 214.0 * core + l, 196.0 + 60.0 * core + l, 186.0 + 62.0 * core + l]
                        }
                    }
                    .map(|c: f32| c.clamp(0.0, 255.0) as u8);
                    [r, g, b, 255]
                } else if d < 1.6 {
                    [22, 16, 34, 255]
                } else if under < 0.2 {
                    match stuff {
                        Stuff::Salt => [150, 84, 118, 255],
                        Stuff::Brass => [112, 74, 48, 255],
                        Stuff::Glow => [14, 92, 104, 255],
                    }
                } else if under < 1.6 {
                    [22, 16, 34, 255]
                } else {
                    if stuff == Stuff::Glow {
                        let light = (1.0 - (d - 1.0) / 15.0).clamp(0.0, 1.0).powi(2);
                        if light > 0.02 {
                            halo.push(((i - ROOM) as i16, (j - ROOM) as i16, (150.0 * light) as u8));
                        }
                    }
                    continue;
                };
                dots.push(((i - ROOM) as i16, (j - ROOM) as i16, ink));
            }
        }
        Logo { wanted: wide, high: h - 2 * ROOM, dots, halo }
    }
}

/// Flat faces that catch the light differently, each with a thin bright edge: the nearest of a few points in every square decides.
fn crystal(x: f32, y: f32, v: f32, slope: f32, rough: f32) -> [f32; 3] {
    let (x, y) = (x * 5.2 + y * 1.6, y * 3.6);
    let (cx, cy) = (x.floor() as i32, y.floor() as i32);
    let (mut first, mut second, mut face) = (9.0f32, 9.0f32, 0);
    for j in cy - 1..=cy + 1 {
        for i in cx - 1..=cx + 1 {
            let (px, py) = (i as f32 + grain(i, j, 51) as f32 / 255.0, j as f32 + grain(i, j, 52) as f32 / 255.0);
            let d = (px - x).hypot(py - y);
            if d < first {
                (second, first, face) = (first, d, grain(i, j, 53));
            } else if d < second {
                second = d;
            }
        }
    }
    let light = (face as f32 / 255.0 - 0.45) * 66.0 - slope * 60.0 + rough * 8.0;
    let seam = if second - first < 0.09 { 26.0 } else { 0.0 };
    // White above, pink where it stands in the sea.
    [252.0 + light + seam, 236.0 - 74.0 * v + light + seam, 240.0 - 40.0 * v + light + seam]
}
