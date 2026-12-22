//! The pictures of all units and buildings, cut out of the sheets of the forge by `portraits.py`. Without the engine.

use sg_canvas::Picture;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, PoisonError},
};

const SIDE: usize = 72;
const NAME: usize = 12;
const INKS: usize = 3 * 64;
const ONE: usize = NAME + INKS + SIDE * SIDE;
static ALL: &[u8] = include_bytes!("portraits.bin");
type Made = BTreeMap<(String, i32), Option<Arc<Picture>>>;
static MADE: Mutex<Made> = Mutex::new(BTreeMap::new());

/// `side` dots wide and high; kept once it was made. `None` when there is no such picture.
pub fn of(key: &str, side: i32) -> Option<Arc<Picture>> {
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    made.entry((key.to_owned(), side)).or_insert_with(|| make(key, side.clamp(8, 288) as usize).map(Arc::new)).clone()
}

fn make(key: &str, side: usize) -> Option<Picture> {
    let one = ALL.chunks_exact(ONE).find(|r| r[..NAME].iter().copied().take_while(|b| *b != 0).eq(key.bytes()))?;
    let (inks, dots) = (&one[NAME..NAME + INKS], &one[NAME + INKS..]);
    let ink = |x: usize, y: usize| {
        let i = usize::from(dots[y * SIDE + x]) * 3;
        [f32::from(inks[i]), f32::from(inks[i + 1]), f32::from(inks[i + 2])]
    };
    let mut out = Picture::new(side, side);
    // Each new dot is the middle of what it covers: soft when it becomes smaller, sharp when it becomes larger.
    let step = SIDE as f32 / side as f32;
    let share = |i: usize, new: usize| {
        let (from, to) = (new as f32 * step, (new + 1) as f32 * step);
        ((i + 1) as f32).min(to) - (i as f32).max(from)
    };
    let span = |new: usize| (new as f32 * step) as usize..(((new + 1) as f32 * step).ceil() as usize).min(SIDE);
    for y in 0..side {
        for x in 0..side {
            let (mut sum, mut all) = ([0.0f32; 3], 0.0f32);
            for j in span(y) {
                for i in span(x) {
                    let part = (share(i, x) * share(j, y)).max(0.0);
                    let c = ink(i, j);
                    (0..3).for_each(|k| sum[k] += c[k] * part);
                    all += part;
                }
            }
            let [r, g, b] = sum.map(|v| (v / all.max(0.0001)) as u8);
            out.set(x as i32, y as i32, [r, g, b, 255]);
        }
    }
    Some(out)
}

/// Somebody cut out of the dark behind the picture: dots with their place, and the light around whoever shines.
pub struct Figure {
    pub solid: Vec<(i32, i32, [u8; 3])>,
    pub shine: Vec<(i32, i32, [u8; 3])>,
    /// The lowest row, and from where to where the feet stand.
    pub foot: i32,
    pub stand: (i32, i32),
}
pub fn figure(key: &str, shines: bool) -> Option<Figure> {
    let one = ALL.chunks_exact(ONE).find(|r| r[..NAME].iter().copied().take_while(|b| *b != 0).eq(key.bytes()))?;
    let dots: Vec<[u8; 3]> = one[NAME + INKS..]
        .iter()
        .map(|i| {
            let at = NAME + usize::from(*i) * 3;
            [one[at], one[at + 1], one[at + 2]]
        })
        .collect();
    // What is dark and hangs together with the rim lies behind. Round lamps it is lighter, and becomes light.
    let behind = |c: [u8; 3]| {
        let (low, high) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
        if shines { high <= 112 } else { high <= 66 && high - low <= 24 }
    };
    let mut away = vec![false; SIDE * SIDE];
    let mut next: Vec<usize> = (0..SIDE).flat_map(|i| [i, i * SIDE, i * SIDE + SIDE - 1, (SIDE - 1) * SIDE + i]).collect();
    while let Some(at) = next.pop() {
        if away[at] || !behind(dots[at]) {
            continue;
        }
        away[at] = true;
        let (x, y) = (at % SIDE, at / SIDE);
        if x > 0 {
            next.push(at - 1);
        }
        if x + 1 < SIDE {
            next.push(at + 1);
        }
        if y > 0 {
            next.push(at - SIDE);
        }
        if y + 1 < SIDE {
            next.push(at + SIDE);
        }
    }
    let foot = (0..SIDE).rev().find(|y| (0..SIDE).filter(|x| !away[y * SIDE + x]).count() >= 3)?;
    let mut f = Figure { solid: Vec::new(), shine: Vec::new(), foot: foot as i32, stand: (SIDE as i32, 0) };
    for (at, c) in dots.iter().enumerate().take((foot + 1) * SIDE) {
        let (x, y) = ((at % SIDE) as i32, (at / SIDE) as i32);
        if !away[at] {
            f.solid.push((x, y, *c));
            if y + 6 >= f.foot {
                f.stand = (f.stand.0.min(x), f.stand.1.max(x));
            }
        } else if shines && c.iter().any(|v| *v > 44) {
            f.shine.push((x, y, c.map(|v| v.saturating_sub(44))));
        }
    }
    Some(f)
}
