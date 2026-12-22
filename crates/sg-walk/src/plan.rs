//! Where each one goes next: straight on when it sees its goal, else along a field of ways shared by all with the same goal.

use crate::atlas::{Atlas, DIRS, FAR, Key};
use crate::body::{Body, Mood, is_house};
use crate::ground::{Footing, way_out};
use sg_contract::*;

/// New fields a tick, at least 1 and at most 4: as many as make this number of tiles. Who has to wait goes on to its last corner, or
/// straight.
const NEW_TILES: usize = 24_000;
/// Goals in the same square of so many tiles share a field until they are near: a group in rows has a goal for each of them.
const SHARED: u8 = 8;
/// Everybody looks for the next corner at least every so many ticks.
const THINK: u32 = 4;
/// So far one looks for a straight way.
const LOOK: i32 = 14 * ONE;
/// Nearer than this is there.
pub const TOUCH: i32 = ONE / 24;
/// So many tiles ahead on the way for the farthest corner in sight.
const AHEAD: usize = 9;

/// What a `Go` means now.
struct Goal {
    /// The tile it is about, and the building or crystal on it.
    asked: Tile,
    size: (u8, u8),
    /// The place itself; on a building the nearest point of its side.
    pos: Pos,
    /// How much is left until it is near enough.
    left: i32,
}

pub fn plan(w: &World, rules: &Rules, atlas: &mut Atlas, all: &mut [Body]) {
    let version = w.map.changes.wrapping_add(1).max(1);
    let key = |b: &Body| Key { tile: b.walk.tile, size: b.walk.size, moves: b.moves, class: b.class };
    let mut allowed: Vec<Key> = Vec::new();
    for b in all.iter_mut() {
        if !b.air && b.class > 0 {
            shrink(atlas, b);
        }
        if b.walk.ready == version {
            allowed.push(key(b));
        }
    }
    allowed.sort_unstable();
    allowed.dedup();
    let mut waiting: Vec<usize> = Vec::new();
    for (i, b) in all.iter_mut().enumerate() {
        let changed = !same(b.walk.of, b.go);
        if changed {
            (b.walk.stuck, b.walk.best, b.walk.there) = (0, i32::MAX, false);
        }
        b.walk.of = b.go;
        if !b.air && !atlas.is_open(b.at.tile(), b.moves) && !matches!(b.go, Go::Flung(..)) {
            leave_wall(atlas, b);
            continue;
        }
        if matches!(b.go, Go::Stay | Go::Flung(..)) {
            b.walk.there = false;
            b.walk.stuck = 0;
            continue;
        }
        let Some(goal) = goal_of(w, rules, b) else {
            b.walk.there = false;
            b.walk.stuck += 1;
            b.mood = if b.mood == Mood::Moving { Mood::Idle } else { b.mood };
            continue;
        };
        if goal.left <= 0 {
            if let Go::To(p, near) = b.go
                && near < TOUCH
                && (b.air || b.footing(atlas).is_some_and(|g| g.free(b.at.tile(), p)))
            {
                // Exactly there: a wagon unfolds on its tiles.
                b.at = p;
            }
            b.arrive(goal.pos);
            continue;
        }
        // Once it has lined up it stays, unless somebody has pushed it far away.
        if b.walk.there && b.easy && matches!(b.go, Go::To(..)) && b.at.dist(b.walk.stood) < ONE * 3 / 2 {
            b.wants = false;
            b.mood = if b.mood == Mood::Moving { Mood::Idle } else { b.mood };
            continue;
        }
        b.walk.there = false;
        // No way through the crowd, and near enough for an order like "go there".
        let near = [(3 * HZ, 4), (10 * HZ, 8)].iter().any(|(t, n)| b.walk.stuck > *t && goal.left < n * ONE);
        if b.easy && near && matches!(b.go, Go::To(..)) {
            b.arrive(goal.pos);
            continue;
        }
        if b.pace == 0 {
            continue;
        }
        b.wants = true;
        b.most = goal.left + TOUCH / 2;
        if b.air {
            (b.walk.direct, b.walk.way, b.walk.rest) = (true, goal.pos, 0);
            continue;
        }
        if look(w, atlas, b, &goal, version) {
            waiting.push(i);
        }
    }
    let most = (NEW_TILES / w.map.cells.len().max(1)).clamp(1, 4);
    let mut new = 0;
    for i in waiting {
        let b = &mut all[i];
        let k = key(b);
        if allowed.binary_search(&k).is_err() {
            if new >= most {
                // The last corner is better than running at the wall and back.
                if b.at.dist(b.walk.way) < ONE / 4 {
                    b.walk.way = b.walk.tile.middle();
                }
                continue;
            }
            new += 1;
            if let Err(place) = allowed.binary_search(&k) {
                allowed.insert(place, k);
            }
        }
        b.walk.ready = version;
        let field = atlas.field(k);
        if let Some(g) = b.footing(atlas) {
            corner(&g, atlas.far(field), w.map.wide, b);
        }
    }
}

/// The same errand? A pursuit stays the same when only the distance changes.
fn same(a: Go, b: Go) -> bool {
    match (a, b) {
        (Go::Near(x, _), Go::Near(y, _)) => x == y,
        _ => a == b,
    }
}

/// One that is too large for the place where it stands goes as a small one, until it is out.
fn shrink(atlas: &mut Atlas, b: &mut Body) {
    atlas.need(b.moves, 0);
    let t = b.at.tile();
    let Some(net) = atlas.net(b.moves, b.class) else { return };
    let lost = net.label(t) == 0 && net.nearest(0, b.at, 3).is_none();
    // A wagon may unfold close beside a wall: the last steps don't need the room.
    let close = matches!(b.go, Go::To(p, _) if net.label(p.tile()) == 0 && b.at.dist(p) < 4 * ONE && atlas.is_open(p.tile(), b.moves));
    if lost || close {
        b.class = 0;
    } else if b.class == 2 {
        // Wagons take the wide ways. Where there is none, they squeeze through gaps of two tiles; a yard is never locked in for good.
        let to = match b.go {
            Go::To(p, _) => p,
            _ => return,
        };
        atlas.need(b.moves, 1);
        let meets = |class: u8| {
            atlas.net(b.moves, class).is_some_and(|net| {
                let of = |p: Pos| net.nearest(0, p, 4).map(|t| net.label(t));
                of(b.at) == of(to)
            })
        };
        if !meets(2) && meets(1) {
            b.class = 1;
        }
    }
}

fn goal_of(w: &World, rules: &Rules, b: &Body) -> Option<Goal> {
    match b.go {
        Go::To(pos, near) => {
            let most = |n: u8| (i32::from(n) * ONE - 1).max(0);
            let pos = Pos { x: pos.x.clamp(0, most(w.map.wide)), y: pos.y.clamp(0, most(w.map.high)) };
            let asked = pos.tile();
            let shut = w.map.get(asked).is_some_and(|c| c.blocked);
            let left = b.at.dist(pos) - near.max(TOUCH);
            Some(Goal { asked, size: if shut { (1, 1) } else { (0, 0) }, pos, left })
        }
        Go::Near(id, near) => {
            let (me, u) = (w.units.get(b.id)?, w.units.get(id)?);
            if !u.here() || id == b.id {
                return None;
            }
            let left = gap(rules, me, u) - near.max(TOUCH);
            if let Some(size) = rules.kind(u.kind).size
                && is_house(rules, u)
            {
                let asked = tile_of_middle(u.at, size);
                let (hx, hy) = (i32::from(size.0) * ONE / 2, i32::from(size.1) * ONE / 2);
                let pos = Pos { x: b.at.x.clamp(u.at.x - hx, u.at.x + hx), y: b.at.y.clamp(u.at.y - hy, u.at.y + hy) };
                return Some(Goal { asked, size, pos, left });
            }
            let now = u.at.tile();
            let mark = if u.walk.mark.far(now) < 60 { u.walk.mark } else { now };
            let asked = if b.at.tile().far(mark) < 30 { now } else { mark };
            Some(Goal { asked, size: (0, 0), pos: u.at, left })
        }
        _ => None,
    }
}

/// Finds the tile to go to and, in sight, the straight way. True: it needs a field.
fn look(w: &World, atlas: &Atlas, b: &mut Body, goal: &Goal, version: u32) -> bool {
    let Some(g) = b.footing(atlas) else { return false };
    let hunts = matches!(b.go, Go::Near(..)) && goal.size == (0, 0);
    // Near the shared goal: now to its own.
    let part = b.walk.shared && b.at.dist(b.walk.tile.middle()) < 5 * ONE;
    let fresh = part || b.walk.looked != version || b.walk.asked != goal.asked;
    if fresh {
        (b.walk.looked, b.walk.asked) = (version, goal.asked);
        let home = match g.net.label(b.at.tile()) {
            0 => g.net.nearest(0, b.at, 3).map_or(0, |t| g.net.label(t)),
            l => l,
        };
        let (mut tile, size, short) = if g.net.label(goal.asked) == home && goal.size == (0, 0) {
            (goal.asked, (0, 0), false)
        } else if goal.size != (0, 0) && atlas.rim_has(b.moves, b.class, goal.asked, goal.size, home) {
            (goal.asked, goal.size, false)
        } else {
            let most = i32::from(w.map.wide.max(w.map.high));
            (g.net.nearest(home, goal.pos, most).unwrap_or(b.at.tile()), (0, 0), true)
        };
        let square = |v: u8| (v / SHARED * SHARED).saturating_add(SHARED / 2);
        let one = Tile::new(square(tile.x), square(tile.y));
        b.walk.shared = !part
            && !short
            && size == (0, 0)
            && g.net.label(one) == home
            && b.at.dist(one.middle()) > 6 * ONE
            && g.line(one.middle(), tile.middle(), None);
        if b.walk.shared {
            tile = one;
        }
        if (tile, size) != (b.walk.tile, b.walk.size) {
            // The leave was for another field.
            (b.walk.ready, b.walk.best, b.walk.way) = (0, i32::MAX, b.at);
        }
        (b.walk.tile, b.walk.size, b.walk.short) = (tile, size, short);
    }
    if !fresh && !b.walk.direct && b.at.dist(b.walk.way) > ONE / 3 && !(w.tick + b.id.0).is_multiple_of(THINK) {
        return false;
    }
    let end = if b.walk.short {
        // The place in that tile that is nearest to the goal.
        let (x, y) = (i32::from(b.walk.tile.x) * ONE, i32::from(b.walk.tile.y) * ONE);
        g.snug(Pos { x: goal.pos.x.clamp(x, x + ONE - 1), y: goal.pos.y.clamp(y, y + ONE - 1) })
    } else if goal.size == (0, 0) && !hunts {
        if g.class == 2 { goal.pos } else { g.snug(goal.pos) }
    } else {
        goal.pos
    };
    if b.walk.short || (goal.size == (0, 0) && !hunts) {
        let left = b.at.dist(end);
        if left <= TOUCH || (b.walk.short && left <= ONE / 4) {
            if matches!(b.go, Go::To(..)) && (b.easy || !b.walk.short) {
                b.arrive(goal.pos);
            } else {
                b.wants = false;
                b.walk.stuck += 1;
            }
            return false;
        }
        if b.walk.short || end != goal.pos {
            b.most = left;
        }
    }
    let wall = (b.walk.size != (0, 0)).then(|| {
        let (x, y) = (i32::from(goal.asked.x) - i32::from(goal.size.0) / 2, i32::from(goal.asked.y) - i32::from(goal.size.1) / 2);
        [x, y, x + i32::from(goal.size.0) - 1, y + i32::from(goal.size.1) - 1]
    });
    // The one it hunts may stand closer to a wall than itself can.
    let sight = if hunts && !b.walk.short { end.toward(b.at, ONE / 2) } else { end };
    let direct = b.at.dist(end) < LOOK && g.line(b.at, sight, wall);
    if direct {
        (b.walk.direct, b.walk.way, b.walk.rest) = (true, end, 0);
        return false;
    }
    if b.walk.direct {
        // Out of sight again.
        (b.walk.direct, b.walk.best) = (false, i32::MAX);
    }
    true
}

/// The farthest place on the way that it can go to straight.
fn corner(g: &Footing, far: &[u16], wide: u8, b: &mut Body) {
    let nr = |t: Tile| usize::from(t.y) * usize::from(wide) + usize::from(t.x);
    let at = |t: Tile| far.get(nr(t)).copied().unwrap_or(FAR);
    let mut t = b.at.tile();
    if at(t) == FAR {
        // Beside the net, for large ones: first back on to it.
        if let Some(back) = g.net.nearest(0, b.at, 4) {
            b.walk.way = back.middle();
            b.walk.rest = i32::from(at(back)) * ONE / 10;
        }
        return;
    }
    let mut way = [t; AHEAD];
    let mut n = 0;
    while n < AHEAD && at(t) > 0 {
        let links = g.net.links(t);
        let mut best: Option<(u32, Tile)> = None;
        for (i, (dx, dy)) in DIRS.iter().enumerate() {
            if links & (1 << i) == 0 {
                continue;
            }
            let next = Tile::new((i32::from(t.x) + dx) as u8, (i32::from(t.y) + dy) as u8);
            let d = u32::from(at(next)) + if i < 4 { 10 } else { 14 };
            if at(next) < at(t) && best.is_none_or(|b| d < b.0) {
                best = Some((d, next));
            }
        }
        let Some((_, next)) = best else { break };
        (way[n], t) = (next, next);
        n += 1;
    }
    let sees = |p: Pos| g.line(b.at, p, None);
    let found = [n, n * 2 / 3, n / 2, n / 3, 1].into_iter().filter(|k| *k > 0).find(|k| sees(way[k - 1].middle()));
    let Some(k) = found else {
        // Squeezed against a corner: over the middle of its own tile.
        let own = b.at.tile().middle();
        b.walk.way = if b.at.dist(own) > ONE / 8 || n == 0 { own } else { way[0].middle() };
        b.walk.rest = i32::from(at(b.at.tile())) * ONE / 10;
        return;
    };
    let tile = way[k - 1];
    let mut end = tile.middle();
    // Not all through the same point: some keep left, some right, as far as there is room.
    let d = b.at.dist(end).max(1);
    let side = [0, 6, -6, 12, -12][(b.id.0 % 5) as usize] * ONE / 10;
    if side != 0 && d > ONE {
        let (ux, uy) = (end.x - b.at.x, end.y - b.at.y);
        for part in [1, 2] {
            let p = Pos { x: end.x - uy * (side / part) / d, y: end.y + ux * (side / part) / d };
            if p.x >= 0 && p.y >= 0 && at(p.tile()) <= at(tile).saturating_add(14) && sees(p) {
                end = p;
                break;
            }
        }
    }
    b.walk.way = end;
    b.walk.rest = i32::from(at(tile)) * ONE / 10;
}

/// Built over, just made, or thrown into a wall: straight to the nearest free place.
fn leave_wall(atlas: &Atlas, b: &mut Body) {
    let Some(g) = b.footing(atlas) else { return };
    let goal = if let Go::To(p, _) = b.go { Some(p) } else { None };
    let out = way_out(atlas, &g, b.moves, b.at, goal, |_| true).or_else(|| {
        let small = Footing { net: g.small, class: 0, ..g };
        way_out(atlas, &small, b.moves, b.at, goal, |_| true)
    });
    if let Some(p) = out {
        b.at = b.at.toward(p, b.pace.max(ONE / 5));
        b.mood = Mood::Ghost;
        b.walk.there = false;
        // The old way began somewhere else.
        (b.walk.looked, b.walk.direct, b.walk.best) = (0, false, i32::MAX);
    }
}
