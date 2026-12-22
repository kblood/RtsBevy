//! The look of all boards, one for each people: painted riveted tin with a hazard stripe and lamps; shell, coral and pearl; lead lines,
//! coloured glass and gold. All share the same measures, so a panel does not ask whose it is.

use crate::{Area, Canvas, DARK, Ink, Picture, icon, width};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skin {
    #[default]
    Rig,
    Brine,
    Vit,
}
/// So wide is the edge of a [`board`]; what is on it begins here.
pub const EDGE: i32 = 7;

pub const GOOD: Ink = [126, 224, 118, 255];
pub const FAIR: Ink = [255, 196, 70, 255];
pub const BAD: Ink = [255, 104, 84, 255];
pub const SALT: Ink = [255, 212, 224, 255];
pub const GLOW: Ink = [122, 255, 214, 255];
pub const SHIELD: Ink = [112, 184, 255, 255];
pub const ENERGY: Ink = [196, 128, 255, 255];

/// Inks for letters and lines.
#[derive(Clone, Copy, Debug)]
pub struct Tones {
    pub text: Ink,
    pub quiet: Ink,
    pub title: Ink,
    /// Lines and small ornaments.
    pub trim: Ink,
    /// Sunken fields.
    pub well: Ink,
}
impl Skin {
    pub const ALL: [Skin; 3] = [Skin::Rig, Skin::Brine, Skin::Vit];
    pub fn tones(self) -> Tones {
        match self {
            Skin::Rig => Tones {
                text: [250, 238, 210, 255],
                quiet: [182, 186, 194, 255],
                title: [255, 210, 122, 255],
                trim: [217, 164, 65, 255],
                well: [28, 32, 41, 255],
            },
            Skin::Brine => Tones {
                text: [250, 236, 214, 255],
                quiet: [160, 196, 204, 255],
                title: [150, 255, 238, 255],
                trim: [255, 125, 107, 255],
                well: [24, 22, 52, 255],
            },
            Skin::Vit => Tones {
                text: [246, 242, 232, 255],
                quiet: [170, 176, 206, 255],
                title: [255, 218, 122, 255],
                trim: [232, 182, 74, 255],
                well: [18, 20, 38, 255],
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    /// The mouse is on it.
    Lit,
    /// Chosen.
    On,
    /// Can't be used now.
    Off,
}

fn grain(x: i32, y: i32, seed: i32) -> i32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed.wrapping_mul(974_711)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 255) as i32
}
pub fn shade(c: Ink, by: i32) -> Ink {
    let f = |v: u8| (i32::from(v) + by).clamp(0, 255) as u8;
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}
pub fn mix(a: Ink, b: Ink, part: i32, of: i32) -> Ink {
    let f = |k: usize| (i32::from(a[k]) + (i32::from(b[k]) - i32::from(a[k])) * part / of.max(1)).clamp(0, 255) as u8;
    [f(0), f(1), f(2), f(3)]
}

/// Lays a surface dot by dot; what is see-through leaves what is there.
fn cover(c: &mut Canvas, a: Area, ink: impl Fn(i32, i32) -> Ink) {
    let part = c.touch(a);
    for y in part.y..part.y + part.h {
        for x in part.x..part.x + part.w {
            let dot = ink(x - a.x, y - a.y);
            if dot[3] > 0 {
                let at = (y as usize * c.width + x as usize) * 4;
                c.dots[at..at + 4].copy_from_slice(&dot);
            }
        }
    }
}
/// Distance from the nearest edge, the place along that edge, and whether light falls on it (above or left).
fn rim(i: i32, j: i32, a: Area) -> (i32, i32, bool) {
    let (right, below) = (a.w - 1 - i, a.h - 1 - j);
    let near = i.min(j).min(right).min(below);
    if near == j {
        (near, i, true)
    } else if near == below {
        (near, i, false)
    } else {
        (near, j, near == i)
    }
}
const CLEAR: Ink = [0, 0, 0, 0];
const PANES: [Ink; 6] =
    [[226, 62, 52, 255], [246, 200, 58, 255], [58, 128, 240, 255], [240, 130, 44, 255], [58, 200, 112, 255], [166, 86, 240, 255]];

/// The ground of a board without its edge.
fn field(skin: Skin, x: i32, y: i32, h: i32) -> Ink {
    match skin {
        Skin::Rig => {
            // Steel sheets, 32 high, with a seam and a few scratches.
            let seam = y.rem_euclid(32);
            let scratch = grain((x + y) / 5, x - y, 3) > 252;
            let by = 5 - 10 * y / h.max(1) + grain(x, y, 5) / 52 + if scratch { 16 } else { 0 };
            shade([56, 63, 77, 250], by + [-14, 9][usize::from(seam == 1)] * i32::from(seam < 2))
        }
        Skin::Brine => {
            // Light that the waves throw on the sea floor.
            let wave = |a: f32, b: f32, s: f32| ((x as f32 * a + y as f32 * b) * 0.16 + ((y as f32) * s).sin() * 1.6).sin();
            let net = (wave(0.8, 0.5, 0.11) + wave(-0.5, 0.9, 0.07)).abs();
            let base = mix([42, 66, 104, 250], [44, 28, 74, 250], y, h);
            shade(base, if net < 0.12 { 20 } else { 0 } + grain(x, y, 9) / 70)
        }
        Skin::Vit => {
            // Large panes in lead, each with a breath of colour.
            let (p, q) = ((x + 2 * y).div_euclid(58), (2 * x - y).div_euclid(74));
            let line = (x + 2 * y).rem_euclid(58) < 2 || (2 * x - y).rem_euclid(74) < 2;
            if line {
                return [22, 24, 38, 250];
            }
            let tint = PANES[(grain(p, q, 7) % 6) as usize];
            shade(mix([40, 46, 80, 250], tint, 10 + grain(p, q, 8) / 24, 100), 6 - 12 * y / h.max(1))
        }
    }
}

/// A board with its edge.
pub fn board(c: &mut Canvas, a: Area, skin: Skin) {
    match skin {
        Skin::Rig => {
            cover(c, a, |i, j| {
                let (near, along, light) = rim(i, j, a);
                if near == 0 && (i.min(a.w - 1 - i) + j.min(a.h - 1 - j)) < 2 {
                    return CLEAR;
                }
                match near {
                    0 => [18, 16, 20, 255],
                    5 => [20, 20, 26, 255],
                    1..=4 if j == near => {
                        let stripe = (i + j).rem_euclid(12) < 6;
                        shade(if stripe { [246, 190, 40, 255] } else { [36, 34, 38, 255] }, 14 - near * 9 - grain(i, j, 1) / 40)
                    }
                    1..=4 => {
                        // Orange paint, worn through to the metal here and there.
                        let worn = grain(along / 3, near / 2, 2) > 238;
                        let base = if worn { [140, 146, 156, 255] } else { [226, 112, 40, 255] };
                        shade(base, if light { 18 - near * 6 } else { -6 - (4 - near) * 12 } + grain(i, j, 4) / 40)
                    }
                    _ => field(skin, i, j, a.h),
                }
            });
            let rivet = |c: &mut Canvas, x: i32, y: i32| {
                c.rect(Area::new(x, y, 2, 2), [255, 214, 140, 255]);
                c.dot(x + 1, y + 1, [120, 60, 24, 255]);
            };
            for x in (16..a.w - 14).step_by(24) {
                rivet(c, a.x + x, a.y + a.h - 4);
            }
            for y in (16..a.h - 10).step_by(24) {
                rivet(c, a.x + 2, a.y + y);
                rivet(c, a.x + a.w - 4, a.y + y);
            }
            for x in [4, a.w - 5] {
                ball(c, a.x + x, a.y + 4, 4, [255, 200, 104, 255], [60, 40, 26, 255]);
            }
        }
        Skin::Brine => {
            cover(c, a, |i, j| {
                let (near, along, light) = rim(i, j, a);
                match near {
                    // A row of small shells, each with its ribs.
                    0..=4 => {
                        let (step, nr) = ((along + 1).rem_euclid(9) - 4, (along + 1).div_euclid(9));
                        let r = step * step + (5 - near) * (5 - near);
                        if r > 27 {
                            return CLEAR;
                        }
                        if r > 19 {
                            return [58, 26, 60, 255];
                        }
                        let base = if nr.rem_euclid(3) == 1 { [244, 222, 182, 255] } else { [244, 118, 102, 255] };
                        shade(base, if step.rem_euclid(2) == 0 { 10 } else { -20 } + if light { 6 } else { -22 })
                    }
                    5 => [30, 16, 48, 255],
                    6 => [38, 150, 150, 255],
                    _ => field(skin, i, j, a.h),
                }
            });
            for (x, y) in [(5, 5), (a.w - 6, 5), (5, a.h - 6), (a.w - 6, a.h - 6)] {
                ball(c, a.x + x, a.y + y, 5, [240, 232, 246, 255], [70, 40, 84, 255]);
            }
        }
        Skin::Vit => {
            cover(c, a, |i, j| {
                let (near, along, light) = rim(i, j, a);
                match near {
                    0 if (i.min(a.w - 1 - i) + j.min(a.h - 1 - j)) < 2 => CLEAR,
                    0 | 5 => [24, 26, 38, 255],
                    1 => shade([232, 182, 74, 255], if light { 20 } else { -46 }),
                    2..=4 => {
                        let (step, nr) = (along.rem_euclid(18), along.div_euclid(18));
                        if step == 0 {
                            return [24, 26, 38, 255];
                        }
                        let pane = PANES[(grain(nr, i32::from(light) + 2 * i32::from(j == near), 6) % 6) as usize];
                        // A glint goes slantwise over each pane.
                        shade(mix(pane, [30, 32, 60, 255], 25, 100), if (step + near) % 9 < 2 { 50 } else { 0 } - near * 6)
                    }
                    6 => [150, 114, 48, 255],
                    _ => field(skin, i, j, a.h),
                }
            });
            for (x, y) in [(5, 5), (a.w - 6, 5), (5, a.h - 6), (a.w - 6, a.h - 6)] {
                for d in -5..=5i32 {
                    let r = 5 - d.abs();
                    c.rect(Area::new(a.x + x - r, a.y + y + d, 2 * r + 1, 1), [40, 34, 30, 255]);
                    if r > 0 {
                        c.rect(Area::new(a.x + x - r + 1, a.y + y + d, 2 * r - 1, 1), shade([240, 192, 86, 255], -d * 10));
                    }
                }
                c.rect(Area::new(a.x + x - 1, a.y + y - 1, 3, 3), [250, 246, 232, 255]);
            }
        }
    }
}

/// A lamp or a pearl.
fn ball(c: &mut Canvas, x: i32, y: i32, r: i32, ink: Ink, line: Ink) {
    for j in -r..=r {
        for i in -r..=r {
            let d = i * i + j * j;
            if d <= r * r {
                let edge = d > (r - 1) * (r - 1);
                let shine = (i + r / 3 + 1).pow(2) + (j + r / 3 + 1).pow(2);
                let dot = if edge {
                    line
                } else if shine <= 1 {
                    [255, 255, 250, 255]
                } else {
                    shade(ink, 14 - 9 * (i + j))
                };
                c.dot(x + i, y + j, dot);
            }
        }
    }
}

/// A sunken field on a board.
pub fn well(c: &mut Canvas, a: Area, skin: Skin) {
    let tones = skin.tones();
    cover(c, a, |x, y| {
        let corner = (x == 0 || x == a.w - 1) && (y == 0 || y == a.h - 1);
        if corner {
            return CLEAR;
        }
        if x == 0 || y == 0 {
            return shade(tones.well, -16);
        }
        if x == a.w - 1 || y == a.h - 1 {
            return mix(tones.well, tones.quiet, 1, 3);
        }
        shade(tones.well, grain(x, y, 9) / 60)
    });
}

/// A raised plate that can be pushed.
pub fn plate(c: &mut Canvas, a: Area, skin: Skin, state: State) {
    let tones = skin.tones();
    let (face, edge) = match (skin, state) {
        (Skin::Rig, State::Idle) => ([98, 108, 124, 255], [176, 186, 198, 255]),
        (Skin::Rig, State::Lit) => ([134, 146, 162, 255], [255, 226, 160, 255]),
        (Skin::Rig, State::On) => ([206, 104, 38, 255], [255, 214, 130, 255]),
        (Skin::Rig, State::Off) => ([52, 57, 67, 255], [80, 86, 98, 255]),
        (Skin::Brine, State::Idle) => ([44, 112, 124, 255], [112, 214, 206, 255]),
        (Skin::Brine, State::Lit) => ([58, 148, 154, 255], [190, 255, 244, 255]),
        (Skin::Brine, State::On) => ([214, 92, 84, 255], [255, 214, 184, 255]),
        (Skin::Brine, State::Off) => ([42, 44, 78, 255], [72, 72, 112, 255]),
        (Skin::Vit, State::Idle) => ([72, 84, 142, 255], [232, 182, 74, 255]),
        (Skin::Vit, State::Lit) => ([102, 118, 186, 255], [255, 230, 150, 255]),
        (Skin::Vit, State::On) => ([186, 138, 48, 255], [255, 244, 200, 255]),
        (Skin::Vit, State::Off) => ([42, 45, 68, 255], [96, 84, 62, 255]),
    };
    // The shells' plates are round at the corners, those of glass cut off.
    let cut = match skin {
        Skin::Rig => 1,
        Skin::Brine => 3,
        Skin::Vit => 3,
    };
    cover(c, a, |x, y| {
        let (i, j) = (x.min(a.w - 1 - x), y.min(a.h - 1 - y));
        let slant = if skin == Skin::Brine && (i == 0 || j == 0) { i + j + 1 } else { i + j };
        if slant < cut {
            return CLEAR;
        }
        let near = i.min(j).min(slant - cut);
        if near == 0 {
            return [14, 13, 20, 255];
        }
        if near == 1 {
            return if x < a.w / 2 && x <= y || y == 1 { edge } else { mix(edge, [16, 14, 24, 255], 6, 10) };
        }
        let light = 14 - 30 * y / a.h.max(1);
        match skin {
            Skin::Rig => shade(face, light + grain(x / 3, y, 31) / 40),
            Skin::Brine => shade(face, light + if (x + y * 2).rem_euclid(11) == 0 { 7 } else { 0 }),
            Skin::Vit => shade(face, light + if (x + y).rem_euclid(26) < 4 { 18 } else { 0 }),
        }
    });
    if state == State::On {
        let [r, g, b, _] = tones.title;
        c.frame(Area::new(a.x, a.y, a.w, a.h), [r, g, b, 255]);
    }
}

/// `share` in thousandths.
pub fn bar(c: &mut Canvas, a: Area, share: i32, ink: Ink) {
    c.rect(a, [12, 11, 18, 255]);
    let (room, high) = (a.w - 2, a.h - 2);
    let long = room * share.clamp(0, 1000) / 1000;
    for y in 0..high {
        c.rect(Area::new(a.x + 1, a.y + 1 + y, long, 1), shade(ink, if y == 0 && high > 1 { 42 } else { -46 * y / high.max(1) }));
    }
    if share > 0 && long == 0 {
        c.rect(Area::new(a.x + 1, a.y + 1, 1, high), ink);
    }
}
/// Green, yellow or red, by thousandths.
pub fn health_ink(share: i32) -> Ink {
    match share {
        ..=300 => [232, 66, 50, 255],
        ..=600 => [236, 176, 48, 255],
        _ => [98, 200, 82, 255],
    }
}

/// The same picture for something that can't be had now: only its shape in grey.
pub fn grey(m: &Picture) -> Picture {
    let mut out = m.clone();
    for d in out.dots.chunks_exact_mut(4) {
        let v = ((u32::from(d[0]) * 3 + u32::from(d[1]) * 5 + u32::from(d[2]) * 2) / 10) as i32;
        let v = 38 + v * 2 / 5;
        (d[0], d[1], d[2]) = (v as u8, v as u8, (v + 8) as u8);
    }
    out
}

/// Whole pictures, twice as large.
pub fn twice(m: &Picture) -> Picture {
    let mut out = Picture::new(m.wide * 2, m.high * 2);
    for y in 0..out.high {
        for x in 0..out.wide {
            let from = (y / 2 * m.wide + x / 2) * 4;
            let to = (y * out.wide + x) * 4;
            out.dots[to..to + 4].copy_from_slice(&m.dots[from..from + 4]);
        }
    }
    out
}

pub fn put(c: &mut Canvas, x: i32, y: i32, name: &str) {
    c.picture(x, y, &icon(name));
}
/// An icon drawn half as large, 10 by 10, for lists.
pub fn put_small(c: &mut Canvas, x: i32, y: i32, name: &str) {
    let m = icon(name);
    let mut small = Picture::new(m.wide / 2, m.high / 2);
    for j in 0..small.high {
        for i in 0..small.wide {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let at = ((j * 2 + dy) * m.wide + i * 2 + dx) * 4;
                let d = &m.dots[at..at + 4];
                let cover = u32::from(d[3]);
                for k in 0..3 {
                    sum[k] += u32::from(d[k]) * cover;
                }
                sum[3] += cover;
            }
            if sum[3] >= 255 * 2 {
                small.set(i as i32, j as i32, [(sum[0] / sum[3]) as u8, (sum[1] / sum[3]) as u8, (sum[2] / sum[3]) as u8, 255]);
            }
        }
    }
    c.picture(x, y, &small);
}

pub fn text_mid(c: &mut Canvas, mid: i32, y: i32, text: &str, scale: i32, ink: Ink) {
    c.text(mid - width(text) * scale / 2, y, text, scale, ink);
}
pub fn text_right(c: &mut Canvas, right: i32, y: i32, text: &str, scale: i32, ink: Ink) {
    c.text(right - width(text) * scale, y, text, scale, ink);
}
/// Letters with a soft shadow.
pub fn carved(c: &mut Canvas, x: i32, y: i32, text: &str, scale: i32, ink: Ink) {
    c.text(x, y + scale, text, scale, [DARK[0], DARK[1], DARK[2], 190]);
    c.text(x, y, text, scale, ink);
}
