//! Wet ground. It is thought about only when a spring comes, goes or moves or the tide turns; then it creeps tile by tile until it fits.

use sg_contract::*;

/// Ticks from tile to tile: from low to high tide in about 3 s.
const CREEP: u32 = 6;
/// The upgrade `deep_springs`: so many tiles further, at low tide.
const DEEPER: i32 = 2;

#[derive(Clone, Copy, Debug)]
struct Spring {
    at: Pos,
    tile: Tile,
    /// In parts, from its middle.
    radius: i32,
}

fn springs(w: &World, rules: &Rules) -> Vec<Spring> {
    let mut all = Vec::new();
    for (_, u) in w.units.iter() {
        let k = rules.kind(u.kind);
        if k.wets <= 0 || !u.here() || !u.finished() {
            continue;
        }
        let (at, tile) = match k.size {
            Some(size) => (u.at, tile_of_middle(u.at, size)),
            // One that walks: only whole tiles count, or the ground would never come to rest.
            None => (u.at.tile().middle(), u.at.tile()),
        };
        let deep = if w.player(u.player).knows(rules, "deep_springs") { DEEPER } else { 0 };
        all.push(Spring { at, tile, radius: (k.wets + deep) * ONE * if w.tide.high { 2 } else { 1 } });
    }
    all
}
fn key_of(springs: &[Spring]) -> u64 {
    let parts = springs.iter().flat_map(|s| [s.at.x, s.at.y, s.radius]);
    parts.fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ u64::from(v as u32)).wrapping_mul(0x0100_0000_01b3)) | 1
}
fn soaks(c: &Cell) -> bool {
    matches!(c.ground, Ground::Land | Ground::Basin)
}
/// Water creeps from `a` to `b`, which share a side: not over cliffs, but over ramps, and under buildings.
fn flows(a: &Cell, b: &Cell) -> bool {
    let (low, high) = if a.level <= b.level { (a, b) } else { (b, a) };
    soaks(a) && soaks(b) && (low.level == high.level || (low.ramp && high.level == low.level + 1))
}
fn sides(map: &Map, t: Tile) -> [Option<Tile>; 4] {
    let (x, y) = (i32::from(t.x), i32::from(t.y));
    [map.at(x + 1, y), map.at(x - 1, y), map.at(x, y + 1), map.at(x, y - 1)]
}

/// What will be wet when all has come to rest.
fn goal(map: &Map, springs: &[Spring]) -> Vec<bool> {
    let mut wet = vec![false; map.cells.len()];
    let mut seen = vec![0u32; map.cells.len()];
    let mut open = Vec::new();
    for (i, s) in springs.iter().enumerate() {
        let mark = i as u32 + 1;
        if !map.get(s.tile).is_some_and(soaks) {
            continue;
        }
        let most = i64::from(s.radius) * i64::from(s.radius);
        seen[map.nr(s.tile)] = mark;
        open.push(s.tile);
        while let Some(t) = open.pop() {
            wet[map.nr(t)] = true;
            for n in sides(map, t).into_iter().flatten() {
                let nr = map.nr(n);
                if seen[nr] != mark && n.middle().dist2(s.at) <= most && flows(&map[t], &map[n]) {
                    seen[nr] = mark;
                    open.push(n);
                }
            }
        }
    }
    wet
}

pub fn step(w: &mut World, rules: &Rules) {
    let springs = springs(w, rules);
    let key = key_of(&springs);
    if w.tide.wet_for != key {
        let first = w.tide.wet_for == 0;
        w.tide.wet_for = key;
        if first {
            // The game begins on ground that has long been wet.
            let goal = goal(&w.map, &springs);
            for (c, wet) in w.map.cells.iter_mut().zip(goal) {
                c.wet = wet;
            }
            w.tide.wet_changes += 1;
            return;
        }
        if w.tide.wet_next == 0 {
            w.tide.wet_next = w.tick;
        }
    }
    if w.tide.wet_next == 0 || w.tick < w.tide.wet_next {
        return;
    }
    let goal = goal(&w.map, &springs);
    let turned = creep(&w.map, &goal, &springs);
    for nr in &turned {
        w.map.cells[*nr].wet = goal[*nr];
    }
    if turned.is_empty() {
        w.tide.wet_next = 0;
    } else {
        w.tide.wet_changes += 1;
        w.tide.wet_next = w.tick + CREEP;
    }
}
/// The tiles that change now: next to wet ones when it grows, at the rim when it dries.
fn creep(map: &Map, goal: &[bool], springs: &[Spring]) -> Vec<usize> {
    let (mut turned, mut left) = (Vec::new(), Vec::new());
    for (nr, c) in map.cells.iter().enumerate() {
        if c.wet == goal[nr] {
            continue;
        }
        let t = map.tile(nr);
        let turns = if goal[nr] {
            springs.iter().any(|s| s.tile == t) || sides(map, t).into_iter().flatten().any(|n| map[n].wet && flows(c, &map[n]))
        } else {
            sides(map, t).into_iter().any(|n| n.is_none_or(|n| !map[n].wet || !flows(c, &map[n])))
        };
        if turns { turned.push(nr) } else { left.push(nr) }
    }
    // Puddles between springs have no rim; they go last.
    if turned.is_empty() { left } else { turned }
}
