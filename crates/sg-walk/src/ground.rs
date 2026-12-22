//! Bodies against walls: may one stand here, step there, see its goal.

use crate::atlas::{Atlas, DIRS, Net, ring_of};
use sg_contract::*;

/// Bodies wider than this keep only this much from walls: ways lead through the middles of tiles.
pub const HARD: i32 = ONE * 45 / 100;

/// The map as one body meets it.
#[derive(Clone, Copy)]
pub struct Footing<'a> {
    pub small: &'a Net,
    /// The same as `small` for class 0.
    pub net: &'a Net,
    pub class: u8,
    /// How far its middle keeps from walls.
    pub hard: i32,
}
impl<'a> Footing<'a> {
    pub fn of(atlas: &'a Atlas, moves: Moves, class: u8, radius: i32) -> Option<Footing<'a>> {
        Some(Footing { small: atlas.net(moves, 0)?, net: atlas.net(moves, class)?, class, hard: radius.min(HARD) })
    }
    /// Can it come from `prev` (its tile, or one beside it) and stand at `p`?
    pub fn free(&self, prev: Tile, p: Pos) -> bool {
        self.free_by(prev, p, self.hard)
    }
    pub fn free_by(&self, prev: Tile, p: Pos, hard: i32) -> bool {
        if p.x < 0 || p.y < 0 {
            return false;
        }
        let t = p.tile();
        if !self.small.joined(prev, t) {
            return false;
        }
        // Who stands where it is too narrow for it may leave, but none goes in.
        if self.class > 0 && self.net.label(prev) != 0 && !self.net.joined(prev, t) {
            return false;
        }
        if self.class == 2 && self.net.label(t) != 0 {
            return true;
        }
        let links = self.small.links(t);
        if links == 255 {
            return true;
        }
        let (x, y) = (p.x - i32::from(t.x) * ONE, p.y - i32::from(t.y) * ONE);
        DIRS.iter().enumerate().all(|(i, (dx, dy))| links & (1 << i) != 0 || reach_in(x, y, *dx, *dy) >= hard)
    }
    /// The nearest place in the same tile that keeps off the walls.
    pub fn snug(&self, p: Pos) -> Pos {
        let t = p.tile();
        let links = self.small.links(t);
        let (x0, y0) = (i32::from(t.x) * ONE, i32::from(t.y) * ONE);
        let shut = |i: usize| links & (1 << i) == 0;
        let keep = self.hard;
        let low = |s: bool| if s { keep } else { 0 };
        let high = |s: bool| if s { ONE - keep } else { ONE - 1 };
        let mut q = Pos { x: (p.x - x0).clamp(low(shut(2)), high(shut(0))), y: (p.y - y0).clamp(low(shut(3)), high(shut(1))) };
        for (i, (dx, dy)) in DIRS.iter().enumerate().skip(4) {
            let d = reach_in(q.x, q.y, *dx, *dy);
            if shut(i) && d < keep {
                let corner = Pos { x: if *dx > 0 { ONE } else { 0 }, y: if *dy > 0 { ONE } else { 0 } };
                if d == 0 {
                    q = Pos { x: corner.x - dx * keep, y: corner.y - dy * keep };
                } else {
                    let out = |c: i32, v: i32| c + (v - c) * (keep + 2) / d;
                    q = Pos { x: out(corner.x, q.x), y: out(corner.y, q.y) };
                }
            }
        }
        Pos { x: x0 + q.x.clamp(0, ONE - 1), y: y0 + q.y.clamp(0, ONE - 1) }
    }
    /// Can it go straight? Ends with success where the way meets `goal`, a building: tiles from x0, y0 to x1, y1.
    pub fn line(&self, from: Pos, to: Pos, goal: Option<[i32; 4]>) -> bool {
        let n = from.dist(to) / (ONE / 2) + 1;
        let mut prev = from.tile();
        for k in 1..=n {
            let go = |a: i32, b: i32| a + (i64::from(b - a) * i64::from(k) / i64::from(n)) as i32;
            let p = Pos { x: go(from.x, to.x), y: go(from.y, to.y) };
            let t = p.tile();
            if let Some([x0, y0, x1, y1]) = goal {
                let (x, y) = (i32::from(t.x), i32::from(t.y));
                // One step before the wall is near enough.
                if x >= x0 && x <= x1 && y >= y0 && y <= y1 {
                    return true;
                }
                let near = |a: i32| a - self.hard;
                if p.x > near(x0 * ONE) && p.x < (x1 + 1) * ONE + self.hard && p.y > near(y0 * ONE) && p.y < (y1 + 1) * ONE + self.hard {
                    return self.small.joined(prev, t);
                }
            }
            if !self.free(prev, p) {
                return false;
            }
            prev = t;
        }
        true
    }
}
/// How far a place inside a tile is from its side or corner in direction `dx`, `dy`.
fn reach_in(x: i32, y: i32, dx: i32, dy: i32) -> i32 {
    let along = |v: i32, d: i32| match d {
        1 => ONE - v,
        -1 => v,
        _ => 0,
    };
    let (a, b) = (along(x, dx), along(y, dy));
    if dx != 0 && dy != 0 { (a * a + b * b).isqrt() } else { a + b }
}

/// The nearest place where such a body can stand, for one that is inside a building or a rock: on its own level, if there is any, and
/// rather on the side where it wants to go. `ok` may refuse places.
pub fn way_out(atlas: &Atlas, g: &Footing, moves: Moves, at: Pos, goal: Option<Pos>, ok: impl Fn(Pos) -> bool) -> Option<Pos> {
    let t = at.tile();
    let level = if moves == Moves::Climbs { None } else { atlas.level(t) };
    for strict in [true, false] {
        if strict && level.is_none() {
            continue;
        }
        let mut best: Option<(i64, Pos)> = None;
        for ring in 0..=24 {
            if let Some((_, p)) = best
                && ring > 1 + at.dist(p) / ONE
            {
                break;
            }
            for (x, y) in ring_of(i32::from(t.x), i32::from(t.y), ring) {
                let Some(nr) = g.small.nr(x, y) else { continue };
                let tile = Tile::new(x as u8, y as u8);
                if g.small.label(tile) == 0 || g.net.label(tile) == 0 || (strict && atlas.level(tile) != level) {
                    continue;
                }
                let inside = Pos { x: at.x.clamp(x * ONE, (x + 1) * ONE - 1), y: at.y.clamp(y * ONE, (y + 1) * ONE - 1) };
                let p = g.snug(inside);
                if !ok(p) {
                    continue;
                }
                let far = i64::from(at.dist(p)) + goal.map_or(0, |to| i64::from(p.dist(to)) / 2);
                // Equal ones: the first tile, so everything stays the same each time.
                let score = far * 100_000 + nr as i64;
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, p));
                }
            }
        }
        if let Some((_, p)) = best {
            return Some(p);
        }
    }
    None
}
