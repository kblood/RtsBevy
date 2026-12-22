//! The look of the menus: boards of wet slate with a rim of sand and shell, and letters in cream. Engine-free.

use crate::portraits;
use sg_canvas::{Area, Canvas, DARK, Ink, Picture, width};
use sg_contract::People;

pub const SLATE: Ink = [27, 33, 50, 246];
pub const POOL: Ink = [17, 21, 34, 250];
pub const SAND: Ink = [214, 178, 122, 255];
pub const SAND_LIGHT: Ink = [255, 230, 176, 255];
pub const SAND_DARK: Ink = [112, 84, 66, 255];
/// Letters, and quieter ones.
pub const CREAM: Ink = [246, 236, 216, 255];
pub const MIST: Ink = [164, 170, 188, 255];
pub const QUIET: Ink = [104, 110, 130, 255];
pub const SALT: Ink = [255, 196, 206, 255];
pub const GLOW: Ink = [125, 255, 236, 255];
pub const GOLD: Ink = [255, 206, 104, 255];
pub const GOOD: Ink = [138, 226, 140, 255];
pub const BAD: Ink = [255, 116, 96, 255];
/// The players', the same as `sg_view::COLOURS`.
pub const PLAYERS: [Ink; 4] = [[62, 134, 255, 255], [242, 66, 58, 255], [250, 191, 38, 255], [84, 217, 96, 255]];

pub fn of_people(p: People) -> Ink {
    match p {
        People::Rig => [244, 142, 66, 255],
        People::Brine => [62, 200, 188, 255],
        People::Vit => [206, 164, 255, 255],
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Idle,
    /// The mouse or the keyboard is on it.
    Lit,
    /// Chosen.
    On,
    /// Can't be used now.
    Off,
}

pub fn grain(x: i32, y: i32, seed: i32) -> i32 {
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

/// Lays a surface dot by dot; the four corner dots stay free.
fn cover(c: &mut Canvas, a: Area, ink: impl Fn(i32, i32) -> Ink) {
    let part = c.touch(a);
    for y in part.y..part.y + part.h {
        for x in part.x..part.x + part.w {
            let (i, j) = (x - a.x, y - a.y);
            if (i == 0 || i == a.w - 1) && (j == 0 || j == a.h - 1) {
                continue;
            }
            let at = (y as usize * c.width + x as usize) * 4;
            c.dots[at..at + 4].copy_from_slice(&ink(i, j));
        }
    }
}

/// Wet slate with ripples such as the sea leaves in sand, and a rim.
pub fn board(c: &mut Canvas, a: Area) {
    cover(c, a, |x, y| {
        let wave = ((x as f32 * 0.045).sin() * 3.0 + (x as f32 * 0.013 + 2.0).sin() * 5.0) as i32;
        let ripple = match (y + wave).rem_euclid(9) {
            0 => 5,
            1 => 2,
            5 => -3,
            _ => 0,
        };
        shade(SLATE, ripple + 9 - 20 * y / a.h.max(1) + grain(x, y, 5) / 52 - 2)
    });
    let ring = |c: &mut Canvas, by: i32, top: Ink, low: Ink| {
        let (x, y, w, h) = (a.x + by, a.y + by, a.w - 2 * by, a.h - 2 * by);
        c.rect(Area::new(x + 1, y, w - 2, 1), top);
        c.rect(Area::new(x, y + 1, 1, h - 2), top);
        c.rect(Area::new(x + 1, y + h - 1, w - 2, 1), low);
        c.rect(Area::new(x + w - 1, y + 1, 1, h - 2), low);
    };
    ring(c, 0, [10, 12, 20, 255], [8, 9, 16, 255]);
    ring(c, 1, SAND, SAND_DARK);
    ring(c, 2, [14, 18, 28, 255], [58, 66, 88, 255]);
    if a.w > 60 && a.h > 40 {
        for (x, y) in [(5, 5), (a.w - 6, 5), (5, a.h - 6), (a.w - 6, a.h - 6)] {
            pearl(c, a.x + x, a.y + y);
        }
    }
}
fn pearl(c: &mut Canvas, x: i32, y: i32) {
    c.rect(Area::new(x - 1, y - 2, 3, 5), SALT);
    c.rect(Area::new(x - 2, y - 1, 5, 3), SALT);
    c.rect(Area::new(x, y + 1, 2, 1), shade(SALT, -60));
    c.dot(x - 1, y - 1, [255, 255, 255, 255]);
}

/// A sunken field on a board.
pub fn pool(c: &mut Canvas, a: Area) {
    cover(c, a, |x, y| {
        let edge = if y == 0 || x == 0 {
            -10
        } else if y == a.h - 1 || x == a.w - 1 {
            30
        } else {
            0
        };
        shade(POOL, edge + grain(x, y, 9) / 64 - 2)
    });
}

/// A raised plate that can be pushed.
pub fn plate(c: &mut Canvas, a: Area, state: State) {
    let (face, edge) = match state {
        State::Idle => ([52, 66, 92, 255], SAND),
        State::Lit => ([78, 98, 128, 255], SAND_LIGHT),
        State::On => ([176, 84, 72, 255], SAND_LIGHT),
        State::Off => ([36, 41, 56, 255], [76, 80, 98, 255]),
    };
    cover(c, a, |x, y| {
        if x == 0 || y == 0 || x == a.w - 1 || y == a.h - 1 {
            return [9, 11, 19, 255];
        }
        if y == 1 || x == 1 {
            return edge;
        }
        if y == a.h - 2 || x == a.w - 2 {
            return mix(edge, [12, 14, 24, 255], 6, 10);
        }
        shade(face, 12 - 26 * y / a.h.max(1) + grain(x, y / 2, 31) / 60)
    });
}

/// `share` in thousandths.
pub fn bar(c: &mut Canvas, a: Area, share: i32, ink: Ink) {
    c.rect(a, [10, 12, 20, 255]);
    let (room, high) = (a.w - 2, a.h - 2);
    let long = (room * share.clamp(0, 1000) / 1000).max(i32::from(share > 0));
    for y in 0..high {
        c.rect(Area::new(a.x + 1, a.y + 1 + y, long, 1), shade(ink, if y == 0 { 40 } else { -46 * y / high.max(1) }));
    }
}

/// The picture of a unit or building, `side` dots wide, with a thin edge; one without a picture shows its people's sign.
pub fn portrait(c: &mut Canvas, a: Area, key: &str, people: People, edge: Ink) {
    c.rect(a, [9, 11, 19, 255]);
    let inner = Area::new(a.x + 1, a.y + 1, a.w - 2, a.h - 2);
    match portraits::of(key, inner.w.min(inner.h)) {
        Some(m) => c.picture(inner.x, inner.y, &m),
        None => {
            pool(c, inner);
            sign(c, inner.x + (inner.w - 20) / 2, inner.y + (inner.h - 20) / 2, people_sign(people));
        }
    }
    c.frame(a, edge);
}

pub fn people_sign(p: People) -> &'static str {
    match p {
        People::Rig => "rig",
        People::Brine => "brine",
        People::Vit => "vit",
    }
}
pub fn sign(c: &mut Canvas, x: i32, y: i32, name: &str) {
    c.picture(x, y, &crate::signs::sign(name));
}
/// A sign drawn half as large, 10 by 10, for low buttons.
pub fn sign_small(c: &mut Canvas, x: i32, y: i32, name: &str) {
    c.picture(x, y, &half(&crate::signs::sign(name)));
}
fn half(m: &Picture) -> Picture {
    let mut small = Picture::new(m.wide / 2, m.high / 2);
    for j in 0..small.high {
        for i in 0..small.wide {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let at = ((j * 2 + dy) * m.wide + i * 2 + dx) * 4;
                let d = &m.dots[at..at + 4];
                let cover = u32::from(d[3]);
                (0..3).for_each(|k| sum[k] += u32::from(d[k]) * cover);
                sum[3] += cover;
            }
            if sum[3] >= 255 * 2 {
                small.set(i as i32, j as i32, [(sum[0] / sum[3]) as u8, (sum[1] / sum[3]) as u8, (sum[2] / sum[3]) as u8, 255]);
            }
        }
    }
    small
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
