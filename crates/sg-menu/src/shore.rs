//! The start screen's picture: a moon shore in the evening. The planet stands over the sea, the tide comes and goes behind the letters,
//! and when it is out one sees what everybody fights for: salt, and vents with glow.

use crate::{look::grain, portraits};
use sg_canvas::{Canvas, Ink};

/// Seconds from one low tide to the next.
const TIDE: f32 = 26.0;

#[derive(Clone, Copy, Debug, Default)]
struct Vent {
    x: f32,
    y: f32,
    size: f32,
}
/// Who has come down to the shore: two of each people. Where the feet stand, as parts of the picture, and whether it shines.
const GUESTS: [(&str, f32, f32, bool); 6] = [
    ("bulwark", 0.755, 0.79, false),
    ("kettle", 0.405, 0.80, false),
    ("aurora", 0.90, 0.81, true),
    ("snapper", 0.64, 0.95, false),
    ("bosun", 0.475, 0.955, false),
    ("viridian", 0.815, 0.965, true),
];
#[derive(Clone, Debug, Default)]
struct Guest {
    /// Places in the picture that lie in the shadow.
    shadow: Vec<u32>,
    solid: Vec<(u32, [u8; 3])>,
    shine: Vec<(u32, [u8; 3])>,
    /// Above this place it breathes.
    chest: u32,
}

/// Everything that stands still is painted once for each size.
#[derive(Clone, Debug, Default)]
pub struct Shore {
    w: i32,
    h: i32,
    /// Sky and dry ground, without any water.
    still: Vec<[u8; 3]>,
    /// Cliffs and wrecks: they stand before the water. Row and column of a dot, and its ink.
    front: Vec<(u32, [u8; 3])>,
    vents: Vec<Vent>,
    stars: Vec<(u32, u8)>,
    guests: Vec<Guest>,
}

type Rgb = [f32; 3];
fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
fn small(c: Rgb) -> [u8; 3] {
    c.map(|v| v.clamp(0.0, 255.0) as u8)
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// -1 to 1, soft hills.
fn hills(x: f32, seed: i32) -> f32 {
    let f = |i: i32| grain(i, seed, 77) as f32 / 127.5 - 1.0;
    let i = x.floor();
    f(i as i32) + (f(i as i32 + 1) - f(i as i32)) * smooth(x - i)
}
fn clouds(x: f32, y: f32) -> f32 {
    let f = |i: i32, j: i32| grain(i, j, 91) as f32 / 255.0;
    let (mut sum, mut size, mut part) = (0.0, 1.0, 0.5);
    for _ in 0..4 {
        let (px, py) = (x * size, y * size);
        let (i, j) = (px.floor(), py.floor());
        let (u, v) = (smooth(px - i), smooth(py - j));
        let (i, j) = (i as i32, j as i32);
        let top = f(i, j) + (f(i + 1, j) - f(i, j)) * u;
        let low = f(i, j + 1) + (f(i + 1, j + 1) - f(i, j + 1)) * u;
        sum += (top + (low - top) * v) * part;
        (size, part) = (size * 2.1, part * 0.5);
    }
    sum
}

/// Where the sky ends, as a part of the height.
const HORIZON: f32 = 0.33;
/// Where the planet stands, as a part of the width: clear of the letters.
const SUN: f32 = 0.79;

/// 0 is low tide, 1 high.
pub fn tide(now: f32) -> f32 {
    smooth(0.5 - 0.5 * (now / TIDE * std::f32::consts::TAU).cos())
}

impl Shore {
    pub fn draw(&mut self, c: &mut Canvas, now: f32, calm: bool) {
        let (w, h) = (c.width as i32, c.height as i32);
        if (self.w, self.h) != (w, h) {
            self.make(w, h);
        }
        let whole = c.whole();
        c.touch(whole);
        for (to, from) in c.dots.chunks_exact_mut(4).zip(&self.still) {
            to.copy_from_slice(&[from[0], from[1], from[2], 255]);
        }
        self.twinkle(c, if calm { 0.0 } else { now });
        self.water(c, now);
        self.gas(c, now);
        for (at, ink) in &self.front {
            c.dots[*at as usize * 4..*at as usize * 4 + 3].copy_from_slice(ink);
        }
        self.company(c, if calm { 0.0 } else { now });
    }

    /// Each stands on its shadow and breathes: now and then everything above the belt is one dot higher.
    fn company(&self, c: &mut Canvas, now: f32) {
        for (nr, g) in self.guests.iter().enumerate() {
            for at in &g.shadow {
                let at = *at as usize * 4;
                c.dots[at..at + 3].iter_mut().for_each(|v| *v = (u32::from(*v) * 6 / 10) as u8);
            }
            for (at, light) in &g.shine {
                let at = *at as usize * 4;
                (0..3).for_each(|k| c.dots[at + k] = c.dots[at + k].saturating_add(light[k]));
            }
            for (at, ink) in &g.solid {
                c.dots[*at as usize * 4..*at as usize * 4 + 3].copy_from_slice(ink);
            }
            if (now * (1.3 + 0.17 * nr as f32) + nr as f32 * 1.9).sin() > 0.25 {
                for (at, ink) in g.solid.iter().take_while(|d| d.0 < g.chest) {
                    if let Some(up) = (*at as usize).checked_sub(c.width) {
                        c.dots[up * 4..up * 4 + 3].copy_from_slice(ink);
                    }
                }
            }
        }
    }
    fn invite(&mut self) {
        let (w, h) = (self.w, self.h);
        let place = |x: i32, y: i32| (x >= 0 && y >= 0 && x < w && y < h).then(|| (y * w + x) as u32);
        // On a narrow picture the buttons need the left half.
        for (key, x, y, shines) in GUESTS {
            let Some(f) = portraits::figure(key, shines) else { continue };
            let (x0, y0) = ((x * w as f32) as i32 - 36, (y * h as f32) as i32 - f.foot);
            if x0 < w * 32 / 100 {
                continue;
            }
            let mut g = Guest { chest: ((y0 + f.foot * 6 / 10).max(0) * w) as u32, ..Guest::default() };
            let (mid, half) = (x0 + (f.stand.0 + f.stand.1) / 2, (f.stand.1 - f.stand.0) / 2 + 7);
            for j in -5..=5 {
                for i in -half..=half {
                    if (i as f32 / half as f32).powi(2) + (j as f32 / 5.5).powi(2) < 1.0 {
                        g.shadow.extend(place(mid + i, y0 + f.foot + j));
                    }
                }
            }
            g.solid.extend(f.solid.iter().filter_map(|(x, y, ink)| Some((place(x0 + x, y0 + y)?, *ink))));
            g.shine.extend(f.shine.iter().filter_map(|(x, y, ink)| Some((place(x0 + x, y0 + y)?, *ink))));
            self.guests.push(g);
        }
    }

    fn twinkle(&self, c: &mut Canvas, now: f32) {
        for (i, (at, light)) in self.stars.iter().enumerate() {
            let flicker = 0.75 + 0.25 * (now * (0.8 + (i % 7) as f32 * 0.3) + i as f32).sin();
            let add = (f32::from(*light) * flicker) as u8;
            for d in &mut c.dots[*at as usize * 4..*at as usize * 4 + 3] {
                *d = d.saturating_add(add);
            }
        }
    }

    fn water(&self, c: &mut Canvas, now: f32) {
        let (w, h) = (self.w, self.h);
        let horizon = (h as f32 * HORIZON) as i32;
        let (low, high) = (h as f32 * 0.50, h as f32 * 0.83);
        let line = low + (high - low) * tide(now);
        // The edge of the sea for each column: bays, and waves that run up and back.
        let edge: Vec<f32> = (0..w)
            .map(|x| {
                let u = x as f32 / h as f32;
                line + h as f32
                    * (0.030 * hills(u * 2.2 + 3.0, 5)
                        + 0.012 * hills(u * 7.0, 6)
                        + 0.011 * (now * 0.9 + u * 3.0).sin()
                        + 0.006 * (now * 1.7 - u * 9.0).sin())
            })
            .collect();
        for y in horizon..h {
            // Near the horizon everything lies close together.
            let far = (y - horizon) as f32 / (h - horizon) as f32;
            let z = 1.0 / (far + 0.05);
            let sway = (now * 0.35 + z * 0.9).sin();
            let row = (y * w) as usize;
            for x in 0..w {
                let deep = (edge[x as usize] - y as f32) / h as f32;
                let at = (row + x as usize) * 4;
                let d = &mut c.dots[at..at + 3];
                if deep <= 0.0 {
                    // Just left by the sea: dark, and a little of the sky lies on it.
                    let wet = smooth(1.0 + deep / 0.10);
                    if wet > 0.0 {
                        let sky = [214.0, 128.0, 122.0];
                        let shine = 0.10 + 0.10 * (x as f32 * 0.05 * z.min(3.0) + z * 2.0).sin().max(0.0);
                        for k in 0..3 {
                            let dry = f32::from(d[k]);
                            let dark = dry * (1.0 - 0.34 * wet);
                            d[k] = (dark + (sky[k] - dark) * shine * wet) as u8;
                        }
                    }
                    // The last thin lace of foam.
                    if deep > -0.004 {
                        (0..3).for_each(|k| d[k] = ((f32::from(d[k]) + 2.0 * [255.0, 240.0, 232.0][k]) / 3.0) as u8);
                    }
                    continue;
                }
                let u = (x as f32 / w as f32 - 0.5) * z * 0.6;
                let wave = (u * 21.0 + sway * 1.3 + z * 7.0).sin() * 0.5 + (u * 9.0 - now * 0.5 + z * 17.0).sin() * 0.5;
                // The light of the sinking sun lies in a broken road below the planet.
                let sun = (1.0 - ((x as f32 / w as f32 - SUN) / (0.05 + 0.16 * far)).abs()).max(0.0);
                let glint = if wave > 0.62 { (wave - 0.62) * 2.6 } else { 0.0 };
                let surface = lerp([206.0, 122.0, 118.0], [26.0, 92.0, 112.0], smooth(far * 3.4));
                let deepen = lerp(surface, [16.0, 52.0, 88.0], smooth(deep * 2.4) * smooth(far * 4.0) * 0.6);
                let body = smooth(deep / 0.13) * 0.62 + 0.28;
                let mut out = [0.0; 3];
                for k in 0..3 {
                    let bed = f32::from(d[k]);
                    let v = bed * (1.0 - body) + deepen[k] * body + wave * 7.0;
                    out[k] = v + ([255.0, 214.0, 160.0][k] - v) * (glint * (0.22 + 0.9 * sun) + sun * 0.16).min(0.9);
                }
                // Foam where the sea ends, and a second line that follows.
                let foam = if deep < 0.006 {
                    0.9
                } else if deep > 0.024 && deep < 0.031 && wave > -0.2 {
                    0.45
                } else {
                    0.0
                };
                let out = lerp(out, [255.0, 244.0, 236.0], foam);
                d.copy_from_slice(&small(out));
            }
        }
    }

    /// Glow rises from the vents, in the air and under water.
    fn gas(&self, c: &mut Canvas, now: f32) {
        for (nr, v) in self.vents.iter().enumerate() {
            let breath = 0.7 + 0.3 * (now * 1.1 + nr as f32 * 2.0).sin();
            // A pool of light on the ground.
            let r = v.size * 2.6;
            self.light(c, v.x, v.y, r, r * 0.42, 0.42 * breath);
            for i in 0..26 {
                let own = grain(i, nr as i32, 33) as f32 / 255.0;
                let way = (now * (0.10 + 0.08 * own) + own * 7.0 + i as f32 * 0.037).fract();
                let swing = (now * 0.8 + i as f32 * 1.7 + way * 5.0).sin() * v.size * (0.15 + 0.5 * way);
                let size = v.size * (0.16 + 0.34 * way);
                self.light(c, v.x + swing, v.y - way * v.size * 5.0, size, size, 0.5 * (1.0 - way) * (way * 8.0).min(1.0));
            }
        }
    }
    fn light(&self, c: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, power: f32) {
        let (x0, x1) = (((x - rx) as i32).max(0), ((x + rx) as i32 + 1).min(self.w));
        let (y0, y1) = (((y - ry) as i32).max(0), ((y + ry) as i32 + 1).min(self.h));
        for j in y0..y1 {
            for i in x0..x1 {
                let d = ((i as f32 - x) / rx.max(0.5)).powi(2) + ((j as f32 - y) / ry.max(0.5)).powi(2);
                if d < 1.0 {
                    let add = (1.0 - d) * power;
                    let at = (j * self.w + i) as usize * 4;
                    for k in 0..3 {
                        c.dots[at + k] = (f32::from(c.dots[at + k]) + [70.0, 255.0, 226.0][k] * add).min(255.0) as u8;
                    }
                }
            }
        }
    }

    // ---- what is painted once ----
    fn make(&mut self, w: i32, h: i32) {
        let (wf, hf) = (w as f32, h as f32);
        let horizon = (hf * HORIZON) as i32;
        *self = Shore { w, h, still: vec![[0; 3]; (w * h) as usize], ..Shore::default() };
        // The planet: large, with bands and a thin ring, half behind the sea.
        let (px, py, pr) = (wf * SUN, hf * 0.235, hf * 0.215);
        for y in 0..h {
            for x in 0..w {
                let (xf, yf) = (x as f32, y as f32);
                let ink = if y < horizon {
                    let t = yf / horizon as f32;
                    let mut sky = if t < 0.55 {
                        lerp([26.0, 24.0, 58.0], [92.0, 54.0, 104.0], t / 0.55)
                    } else {
                        lerp([92.0, 54.0, 104.0], [255.0, 158.0, 118.0], smooth((t - 0.55) / 0.45))
                    };
                    let veil = clouds(xf / hf * 2.4, t * 5.0 + 4.0);
                    sky = lerp(sky, [255.0, 170.0, 140.0], ((veil - 0.52) * 2.6).clamp(0.0, 0.42) * (0.25 + t));
                    let (dx, dy) = ((xf - px) / pr, (yf - py) / pr);
                    let d = dx.hypot(dy);
                    if d < 1.0 {
                        let ball = (1.0 - d * d).sqrt();
                        let band = (dy * 9.0 + dx * 1.6 + clouds(dx * 3.0 + 9.0, dy * 9.0) * 2.4).sin();
                        let face = lerp([232.0, 164.0, 150.0], [250.0, 214.0, 186.0], band * 0.5 + 0.5);
                        // Lit from below on the right, where the sun went down.
                        let light = (0.30 + 0.75 * (dx * 0.55 + dy * 0.45 + ball * 0.55)).clamp(0.12, 1.1);
                        let globe = face.map(|v| v * light);
                        sky = lerp(sky, globe, ((1.0 - d) * pr * 0.8).min(1.0) * 0.94);
                    } else {
                        let halo = (1.0 - (d - 1.0) / 0.5).clamp(0.0, 1.0).powi(2);
                        sky = lerp(sky, [255.0, 196.0, 160.0], halo * 0.28);
                    }
                    // The ring, seen from its edge; behind the ball above, before it below.
                    let (u, v) = (dx * 0.96 + dy * 0.28, dy * 0.96 - dx * 0.28);
                    let ring = u.hypot(v * 6.5);
                    if ring > 1.35 && ring < 2.05 && (d > 1.0 || v > 0.0) && (ring * 13.0).sin() > -0.55 {
                        sky = lerp(sky, [255.0, 226.0, 196.0], 0.5);
                    }
                    if d > 1.02 && t < 0.8 && grain(x, y, 15) == 7 && grain(x, y, 16) > 90 {
                        self.stars.push(((y * w + x) as u32, (grain(x, y, 17) as f32 * 0.7 * (1.0 - t)) as u8));
                    }
                    sky.map(|v| v + grain(x, y, 2) as f32 / 90.0 - 1.4)
                } else {
                    ground(xf, yf, hf, horizon as f32)
                };
                self.still[(y * w + x) as usize] = small(ink);
            }
        }
        self.scatter();
        self.cliffs();
        self.wreck();
        self.invite();
    }
    fn paint(&mut self, x: i32, y: i32, ink: Rgb, front: bool) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let at = y * self.w + x;
            if front {
                self.front.push((at as u32, small(ink)));
            } else {
                self.still[at as usize] = small(ink);
            }
        }
    }

    /// Salt, stones and vents on the ground of the sea: seen when it is out.
    fn scatter(&mut self) {
        let (w, h) = (self.w as f32, self.h as f32);
        let mut things: Vec<(f32, f32, i32)> = (0..64)
            .map(|i| {
                let f = |about: i32| grain(i, about, 61) as f32 / 255.0;
                (f(1), 0.50 + 0.46 * f(2), if i % 5 < 2 { 0 } else { 1 })
            })
            .collect();
        // Larger heaps where the buttons leave room for them.
        things.extend([(0.50, 0.70, 2), (0.62, 0.62, 2), (0.90, 0.74, 2), (0.79, 0.93, 2), (0.44, 0.90, 2)]);
        things.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (i, (x, y, what)) in things.into_iter().enumerate() {
            let near = (y - HORIZON) / (1.0 - HORIZON);
            let size = h * 0.05 * near;
            let (x, y) = (x * w, y * h);
            match what {
                0 => self.stone(x, y, size * 0.5, i as i32),
                1 => self.crystal(x, y, size * 0.7, i as i32),
                _ => {
                    for (k, (dx, dy, s)) in
                        [(-1.0, -0.25, 1.1), (0.9, -0.2, 1.3), (0.0, 0.0, 1.9), (-0.7, 0.25, 0.9), (0.8, 0.3, 0.8)].into_iter().enumerate()
                    {
                        self.crystal(x + dx * size * 1.1, y + dy * size, size * s, (i * 9 + k) as i32);
                    }
                }
            }
        }
        for (x, y) in [(0.565, 0.80), (0.70, 0.71), (0.955, 0.885)] {
            let size = h * 0.045 * ((y - HORIZON) / (1.0 - HORIZON) + 0.25);
            self.vents.push(Vent { x: x * w, y: y * h, size });
            let (x, y) = (x * w, y * h);
            for j in (-size * 0.6) as i32..=(size * 0.6) as i32 {
                for i in (-size * 1.5) as i32..=(size * 1.5) as i32 {
                    let d = (i as f32 / size / 1.4).hypot(j as f32 / size / 0.55);
                    if d < 1.0 {
                        let rough = grain(i / 2, j / 2, 41) as f32 / 9.0;
                        let ink = if d < 0.5 {
                            [12.0, 60.0, 66.0]
                        } else {
                            [84.0 + rough - 40.0 * d, 64.0 + rough - 30.0 * d, 84.0 + rough - 30.0 * d]
                        };
                        self.paint(x as i32 + i, y as i32 + j, ink, false);
                    }
                }
            }
        }
    }
    fn stone(&mut self, x: f32, y: f32, r: f32, seed: i32) {
        let tone = grain(seed, 3, 19) as f32 / 10.0;
        for j in (-r * 0.7) as i32..=(r * 0.5) as i32 {
            for i in -r as i32..=(r * 1.5) as i32 {
                let (u, v) = (i as f32 / r.max(1.0), j as f32 / (r * 0.6).max(1.0));
                if u.hypot(v) < 1.0 {
                    let light = -v * 34.0 - u * 16.0;
                    self.paint(x as i32 + i, y as i32 + j, [92.0 + tone + light, 78.0 + tone + light, 98.0 + tone + light], false);
                } else if (u - 0.5).hypot(v * 1.6 - 0.5) < 0.9 {
                    self.darken(x as i32 + i, y as i32 + j, 0.8);
                }
            }
        }
    }
    fn darken(&mut self, x: i32, y: i32, by: f32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let d = &mut self.still[(y * self.w + x) as usize];
            *d = d.map(|v| (f32::from(v) * by) as u8);
        }
    }
    /// A pointed prism: a dark, a middle and a bright side.
    fn crystal(&mut self, x: f32, y: f32, high: f32, seed: i32) {
        let lean = grain(seed, 1, 27) as f32 / 255.0 * 0.7 - 0.35;
        let wide = (high * 0.26).max(1.0);
        for j in 0..=high as i32 {
            let v = j as f32 / high.max(1.0);
            let half = wide * ((1.0 - v) * 3.0).min(1.0);
            let mid = x + lean * j as f32;
            for i in -half as i32..=half as i32 {
                let u = i as f32 / wide;
                let light = if u < -0.25 {
                    [255.0, 238.0, 240.0]
                } else if u < 0.35 {
                    [250.0, 200.0, 212.0]
                } else {
                    [196.0, 128.0, 158.0]
                };
                self.paint((mid + i as f32) as i32, (y - j as f32) as i32, lerp(light, [226.0, 150.0, 170.0], (1.0 - v) * 0.4), false);
            }
        }
        for i in 0..(high * 0.8) as i32 {
            for j in 0..(wide * 0.5) as i32 + 1 {
                self.darken((x + wide + i as f32) as i32, y as i32 + j, 0.84);
            }
        }
    }

    /// Chalk on the right, and far away on the left.
    fn cliffs(&mut self) {
        let (w, h) = (self.w as f32, self.h as f32);
        let walls = [(0.0, 0.20, 0.075, 0.352, 3, 0.45), (0.86, 1.0, 0.20, 0.44, 8, 0.0)];
        for (from, to, tall, foot, seed, haze) in walls {
            for x in (from * w) as i32..(to * w) as i32 {
                let u = (x as f32 / w - from) / (to - from);
                // High at the edge of the picture, broken steps towards the sea.
                let grow = if from > 0.0 { u } else { 1.0 - u };
                let step = (hills(u * 9.0, seed) * 0.16 + hills(u * 23.0, seed + 1) * 0.07 + smooth(grow * 1.5)).max(0.0);
                let step = (step * 7.0).floor() / 7.0 * 0.7 + step * 0.3;
                let (bottom, top) = (foot * h + hills(u * 12.0, seed + 2) * h * 0.008, (foot - tall * step) * h);
                for y in top as i32..bottom as i32 {
                    let v = (y as f32 - top) / (bottom - top).max(1.0);
                    let layer = ((y as f32 * 0.9 + hills(x as f32 * 0.04, 12) * 5.0) as i32).rem_euclid(7) == 0;
                    let crack = hills(x as f32 * 0.21, seed + 5) * 26.0;
                    let light = crack - 34.0 * v - if layer { 20.0 } else { 0.0 } + if v < 0.05 { 26.0 } else { 0.0 };
                    let chalk = [214.0 + light, 180.0 + light, 176.0 + light];
                    self.paint(x, y, lerp(chalk, [196.0, 116.0, 124.0], haze), true);
                }
            }
        }
    }
    /// The ribs of a ship that fell from the sky long ago, black against the sea.
    fn wreck(&mut self) {
        let (w, h) = (self.w as f32, self.h as f32);
        let (x0, y0, s) = (w * 0.885, h * 0.565, h * 0.17);
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let tall = s * (0.55 + 0.45 * (t * 2.6).sin());
            for j in 0..=40 {
                let v = j as f32 / 40.0;
                let bend = (v * 1.45).sin();
                let (x, y) = (x0 + (t - 0.5) * s * 1.7 + bend * s * 0.20 - v * v * s * 0.32, y0 + t * s * 0.12 - v * tall);
                let thick = (h * 0.0075 * (1.35 - v)).max(1.0) as i32;
                for dx in 0..=thick {
                    let ink = if dx == 0 { [216.0, 128.0, 92.0] } else { [74.0, 44.0, 62.0] };
                    self.paint(x as i32 + dx, y as i32, ink, true);
                    self.paint(x as i32 + dx, y as i32 + 1, ink, true);
                }
            }
        }
        for i in 0..(s * 1.75) as i32 {
            let t = i as f32 / (s * 1.75);
            for j in 0..(h * 0.012) as i32 + 1 {
                let ink = if j == 0 { [190.0, 108.0, 86.0] } else { [66.0, 40.0, 58.0] };
                self.paint((x0 - s * 0.87) as i32 + i, (y0 + t * s * 0.12 - s * 0.07) as i32 + j, ink, true);
            }
        }
    }
}

/// Sand with the marks of the waves, wet hollows and darker weed.
fn ground(x: f32, y: f32, h: f32, horizon: f32) -> Rgb {
    let far = (y - horizon) / (h - horizon);
    let z = 1.0 / (far + 0.05);
    let (u, v) = (x / h * z * 0.8, z * 3.0);
    let large = clouds(u * 0.8 + 11.0, v * 0.9);
    let ripple = ((v * 9.0 + clouds(u * 2.0, v * 2.0) * 9.0).sin() * 0.5 + 0.5) * smooth(far * 3.0);
    let near = lerp([206.0, 146.0, 128.0], [232.0, 186.0, 146.0], smooth(far * 1.4));
    let mut ink = lerp(near, [150.0, 104.0, 118.0], ((large - 0.38) * 2.6).clamp(0.0, 0.62));
    ink = ink.map(|c| c - 26.0 * ripple * (1.0 - far * 0.4) + grain(x as i32, y as i32, 6) as f32 / 26.0 - 5.0);
    // Pools that the last tide left: they hold the sky.
    let pool = clouds(u * 1.6 + 31.0, v * 2.6 + 7.0);
    if pool > 0.60 && far > 0.12 {
        let deep = ((pool - 0.60) * 14.0).min(1.0);
        ink = if deep < 0.25 {
            lerp(ink, [120.0, 82.0, 100.0], 0.7)
        } else {
            lerp([232.0, 150.0, 136.0], [116.0, 128.0, 160.0], far + deep * 0.2)
        };
    }
    // Darker towards our feet, so that the light lies in the middle.
    ink.map(|c| c * (1.04 - 0.34 * far * far))
}

/// Dark from the left edge, so that the buttons can be read over the picture.
pub fn veil(c: &mut Canvas, wide: i32, from: i32) {
    let high = c.height as i32;
    let ink = |cover: f32| -> Ink { [16, 14, 32, cover as u8] };
    // It comes on slowly from above, else its edge lies across the sea.
    let soft = (high / 6).max(1);
    for x in 0..wide {
        let part = 1.0 - x as f32 / wide as f32;
        let cover = 170.0 * part * part * (3.0 - 2.0 * part);
        for y in 0..soft {
            c.rect(sg_canvas::Area::new(x, from + y, 1, 1), ink(cover * smooth(y as f32 / soft as f32)));
        }
        c.rect(sg_canvas::Area::new(x, from + soft, 1, high - from - soft), ink(cover));
    }
}
