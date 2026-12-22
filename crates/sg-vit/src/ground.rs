//! Places and directions.

use sg_contract::*;

/// Sixteen directions of length [`ONE`].
pub const ROUND: [(i32, i32); 16] = [
    (1024, 0),
    (946, 392),
    (724, 724),
    (392, 946),
    (0, 1024),
    (-392, 946),
    (-724, 724),
    (-946, 392),
    (-1024, 0),
    (-946, -392),
    (-724, -724),
    (-392, -946),
    (0, -1024),
    (392, -946),
    (724, -724),
    (946, -392),
];

/// `parts` from `at` in one of the sixteen directions.
pub fn out_from(at: Pos, way: usize, parts: i32) -> Pos {
    let (x, y) = ROUND[way % 16];
    Pos { x: at.x + x * parts / ONE, y: at.y + y * parts / ONE }
}
/// The one of the sixteen that is nearest to `dir`.
pub fn way_of(dir: Pos) -> usize {
    let along = |i: &usize| i64::from(ROUND[*i].0) * i64::from(dir.x) + i64::from(ROUND[*i].1) * i64::from(dir.y);
    (0..16).max_by_key(along).unwrap_or(0)
}

/// Outside the map there is nothing; `Pos::tile` alone would bring it back in.
pub fn tile_at(map: &Map, p: Pos) -> Option<Tile> {
    if p.x < 0 || p.y < 0 { None } else { map.at(p.x / ONE, p.y / ONE) }
}
pub fn open(map: &Map, p: Pos, m: Moves) -> bool {
    tile_at(map, p).is_some_and(|t| map.open_to(t, m))
}
pub fn level(map: &Map, p: Pos) -> u8 {
    tile_at(map, p).map_or(0, |t| map[t].level)
}

/// Can one be thrown straight from `a` to `b` without going through a wall or up a cliff?
pub fn clear(map: &Map, a: Pos, b: Pos, m: Moves) -> bool {
    let steps = a.dist(b) / (ONE / 2) + 1;
    let mut from = tile_at(map, a);
    for i in 1..=steps {
        let to = tile_at(map, Pos { x: a.x + (b.x - a.x) * i / steps, y: a.y + (b.y - a.y) * i / steps });
        match (from, to) {
            (Some(f), Some(t)) if f == t || map.joined_for(f, t, m) => from = to,
            _ => return false,
        }
    }
    true
}

/// The nearest open place round `at`, up to `far` parts away; not nearer than `near`, and off those in `taken` (place, radius).
pub fn landing(map: &Map, at: Pos, m: Moves, radius: i32, near: i32, far: i32, taken: &[(Pos, i32)]) -> Option<Pos> {
    let free = |p: &Pos| {
        open(map, *p, m)
            && taken.iter().all(|(q, r)| {
                let least = i64::from(radius + r);
                p.dist2(*q) >= least * least
            })
    };
    if near == 0 && free(&at) {
        return Some(at);
    }
    let mut ring = near.max(ONE / 2);
    while ring <= far {
        if let Some(p) = (0..16).map(|i| out_from(at, i, ring)).find(free) {
            return Some(p);
        }
        ring += ONE / 2;
    }
    None
}

/// From `p` to the line between `a` and `b`, squared.
pub fn off_line2(p: Pos, a: Pos, b: Pos) -> i64 {
    let (dx, dy) = (i64::from(b.x - a.x), i64::from(b.y - a.y));
    let long = dx * dx + dy * dy;
    if long == 0 {
        return p.dist2(a);
    }
    let along = (i64::from(p.x - a.x) * dx + i64::from(p.y - a.y) * dy).clamp(0, long);
    let foot = Pos { x: a.x + (dx * along / long) as i32, y: a.y + (dy * along / long) as i32 };
    p.dist2(foot)
}
