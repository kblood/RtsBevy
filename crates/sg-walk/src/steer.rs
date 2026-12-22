//! The steps themselves: round those who stand, aside for friends, along walls, and out of each other.

use crate::atlas::Atlas;
use crate::body::{Body, Mood};
use crate::plan::TOUCH;
use sg_contract::*;

/// Sine and cosine in 1024ths for 0, 30, 60, 90 and 125 degrees: how far one turns aside.
const TURNS: [(i32, i32); 5] = [(0, 1024), (512, 887), (887, 512), (1024, 0), (839, -587)];
/// Squares of the finder.
const SQUARE: i32 = 2 * ONE;
/// Rounds of pushing apart, and the most one is moved in each.
const ROUNDS: usize = 3;
const PUSH: i32 = ONE / 14;
/// After so many ticks without getting nearer it slips through friends who are idle or walking, for so long.
const STUCK: u32 = 30;
const SLIP: u32 = 30;
/// After so many also through those who hold a place, for so long: an army is never locked in by its own guns.
const LOCKED: u32 = 3 * HZ;
const THROUGH: u32 = 3 * HZ;

/// Who is near whom at the start of the tick: `of[at[i]..at[i + 1]]`.
struct Near {
    at: Vec<u32>,
    of: Vec<u32>,
}
impl Near {
    fn new(w: &World, all: &[Body]) -> Near {
        let wide = (usize::from(w.map.wide).div_ceil(2)).max(1);
        let high = (usize::from(w.map.high).div_ceil(2)).max(1);
        let square = |p: Pos| ((p.x / SQUARE).clamp(0, wide as i32 - 1), (p.y / SQUARE).clamp(0, high as i32 - 1));
        const NONE: u32 = u32::MAX;
        let (mut head, mut next) = (vec![NONE; wide * high], vec![NONE; all.len()]);
        // The wagons of large buildings are few: everybody is compared with them.
        let mut large = Vec::new();
        for (i, b) in all.iter().enumerate().rev() {
            if b.radius > ONE {
                large.push(i as u32);
                continue;
            }
            let (x, y) = square(b.at);
            let h = &mut head[y as usize * wide + x as usize];
            next[i] = *h;
            *h = i as u32;
        }
        let mut near = Near { at: Vec::with_capacity(all.len() + 1), of: Vec::with_capacity(all.len() * 8) };
        near.at.push(0);
        for (i, b) in all.iter().enumerate() {
            let mut add = |j: u32| {
                let o = &all[j as usize];
                if j as usize != i && o.air == b.air && o.mood != Mood::Ghost && b.mood != Mood::Ghost {
                    let most = i64::from(b.radius + o.radius + ONE / 2);
                    if o.at.dist2(b.at) < most * most {
                        near.of.push(j);
                    }
                }
            };
            let reach = b.radius + ONE + ONE / 2;
            let (x0, y0) = square(Pos { x: b.at.x - reach, y: b.at.y - reach });
            let (x1, y1) = square(Pos { x: b.at.x + reach, y: b.at.y + reach });
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let mut j = head[y as usize * wide + x as usize];
                    while j != NONE {
                        add(j);
                        j = next[j as usize];
                    }
                }
            }
            large.iter().for_each(|j| add(*j));
            near.at.push(near.of.len() as u32);
        }
        near
    }
    fn of(&self, i: usize) -> &[u32] {
        &self.of[self.at[i] as usize..self.at[i + 1] as usize]
    }
}

/// How near these two may come to each other, middle to middle.
fn apart(a: &Body, b: &Body, now: u32) -> i32 {
    let full = a.radius + b.radius;
    if a.team != b.team {
        return full;
    }
    let (go_a, go_b) = (a.mood == Mood::Moving, b.mood == Mood::Moving);
    if (a.rounds && go_a) || (b.rounds && go_b) {
        return 0;
    }
    // Flyers pass above and below each other.
    if a.air && (go_a || go_b) {
        return full / 3;
    }
    for (x, other) in [(a, b), (b, a)] {
        if x.mood != Mood::Moving {
            continue;
        }
        if x.walk.through > now {
            return 0;
        }
        if x.walk.slips > now && !matches!(other.mood, Mood::Fixed | Mood::Busy) {
            return full / 4;
        }
    }
    // On the march they close up: ramps are narrow.
    if go_a && go_b { full * 3 / 4 } else { full }
}

/// Who attacks together arrives together: those in front wait for the slow ones.
fn march(all: &mut [Body]) {
    struct Troop {
        first: usize,
        many: i64,
        left: i64,
        pace: i32,
    }
    let left = |b: &Body| i64::from(b.walk.rest) + i64::from(b.at.dist(b.walk.way));
    let mut troops: Vec<Troop> = Vec::new();
    let mut of: Vec<(usize, usize)> = Vec::new();
    for (i, b) in all.iter().enumerate() {
        let (true, true, Go::To(goal, _)) = (b.wants, b.march, b.go) else { continue };
        let with = |t: &Troop| {
            let f = &all[t.first];
            matches!(f.go, Go::To(p, _) if p.dist(goal) < 8 * ONE) && f.player == b.player && f.at.dist(b.at) < 12 * ONE
        };
        let nr = troops.iter().position(with).unwrap_or(troops.len());
        if nr == troops.len() {
            troops.push(Troop { first: i, many: 0, left: 0, pace: i32::MAX });
        }
        let t = &mut troops[nr];
        (t.many, t.left, t.pace) = (t.many + 1, t.left + left(b), t.pace.min(b.pace));
        of.push((i, nr));
    }
    for (i, nr) in of {
        let t = &troops[nr];
        // Nobody is slowed down for the last steps.
        if left(&all[i]) + i64::from(ONE) < t.left / t.many && left(&all[i]) > 3 * i64::from(ONE) {
            all[i].pace = all[i].pace.min(t.pace * 4 / 5 + 1);
        }
    }
}

pub fn steer(w: &World, atlas: &Atlas, all: &mut [Body]) {
    march(all);
    let near = Near::new(w, all);
    let crowd = Crowd::of(all);
    for i in 0..all.len() {
        if all[i].wants && all[i].mood == Mood::Moving {
            walk(w, atlas, all, i, near.of(i), &crowd);
        }
    }
    for _ in 0..ROUNDS {
        push(w, atlas, all, &near);
    }
}

/// How much room those take who stand round one goal, so that the next ones know where the crowd ends.
struct Crowd(Vec<(PlayerId, Pos, i64)>);
impl Crowd {
    fn of(all: &[Body]) -> Crowd {
        let mut c = Vec::new();
        for b in all.iter().filter(|b| b.mood != Mood::Moving) {
            if let Some(goal) = b.walk.place
                && b.walk.there
            {
                c.push((b.player, goal, i64::from(b.radius) * i64::from(b.radius)));
            }
        }
        Crowd(c)
    }
    /// From the middle to the edge.
    fn radius(&self, of: &Body, goal: Pos) -> i32 {
        let one = |s: &&(PlayerId, Pos, i64)| s.0 == of.player && s.1.dist2(goal) < i64::from(ONE) * i64::from(ONE);
        let sum: i64 = self.0.iter().filter(one).map(|s| s.2).sum::<i64>() + i64::from(of.radius) * i64::from(of.radius);
        // Circles fill about three quarters of the ground.
        (sum * 4 / 3).isqrt() as i32
    }
}

fn walk(w: &World, atlas: &Atlas, all: &mut [Body], i: usize, near: &[u32], crowd: &Crowd) {
    let now = w.tick;
    let me = &all[i];
    let (at, way) = (me.at, me.walk.way);
    let d = at.dist(way);
    let mut step = me.pace.min(if me.walk.direct { me.most.max(1) } else { ONE });
    if me.air {
        let to = at.toward(way, step);
        turn(&mut all[i], to);
        all[i].at = to;
        return;
    }
    let Some(mut g) = me.footing(atlas) else { return };
    if d == 0 {
        return;
    }
    let tile = at.tile();
    if me.moves == Moves::Climbs {
        let ahead = at.toward(way, ONE / 2).tile();
        let behind = Pos { x: 2 * at.x - at.toward(way, ONE / 2).x, y: 2 * at.y - at.toward(way, ONE / 2).y }.tile();
        if atlas.cliff(tile, ahead) || atlas.cliff(tile, behind) {
            step = (step / 2).max(1);
        }
    }
    // Pushed against a wall: it may go along it, until there is room again.
    while g.hard > 0 && !g.free(tile, at) {
        g.hard = if g.hard > 32 { g.hard / 2 } else { 0 };
    }
    let straight = step.min(d);
    let (dx, dy) = (way.x - at.x, way.y - at.y);
    let side = if me.walk.side == 0 { if me.id.0.is_multiple_of(2) { 1 } else { -1 } } else { i32::from(me.walk.side) };
    let mut stood = false;
    // A second row round a building stands and waits, and only looks for a gap now and then.
    let waits = me.walk.direct && me.walk.stuck > HZ && matches!(me.go, Go::Near(..)) && !(now / 16 + me.id.0).is_multiple_of(4);
    let mut to = None;
    'turns: for (n, (sin, cos)) in TURNS.iter().enumerate() {
        for s in [side, -side] {
            if (n == 0 && s != side) || (n > 0 && waits) {
                continue;
            }
            let (sin, cos) = (i64::from(sin * s), i64::from(*cos));
            let (x, y) = (i64::from(dx), i64::from(dy));
            let len = i64::from(straight);
            // Turned, and as long as the step; from the largest turn on slower, so nobody dances.
            let len = if n == 4 { len / 2 } else { len };
            let p = Pos {
                x: at.x + ((x * cos - y * sin) * len / (1024 * i64::from(d))) as i32,
                y: at.y + ((x * sin + y * cos) * len / (1024 * i64::from(d))) as i32,
            };
            if !g.free(tile, p) {
                continue;
            }
            let mut shut = false;
            for j in near {
                let o = &all[*j as usize];
                if o.mood == Mood::Moving && o.team == me.team {
                    continue;
                }
                let keep = i64::from(apart(me, o, now));
                let after = o.at.dist2(p);
                if after >= keep * keep || after >= o.at.dist2(at) {
                    continue;
                }
                if n == 0 && o.mood != Mood::Moving && lined_up(me, o, crowd) {
                    stood = true;
                }
                // Idle friends step aside, see `push`.
                if o.mood != Mood::Idle || o.team != me.team {
                    shut = true;
                }
            }
            if stood {
                break 'turns;
            }
            if !shut {
                to = Some((p, if n == 0 { 0 } else { s }));
                break 'turns;
            }
        }
    }
    let me = &mut all[i];
    if stood {
        me.arrive(if let Go::To(goal, _) = me.go { goal } else { at });
        return;
    }
    if let Some((p, s)) = to {
        // Straight on for a while: the side is free again.
        me.walk.side = if s != 0 {
            s as i8
        } else if me.walk.stuck == 0 && now.is_multiple_of(16) {
            0
        } else {
            me.walk.side
        };
        turn(me, p);
        me.at = p;
    }
}

/// Is `o` one of those who already stand at my goal, and am I at the edge of their crowd?
fn lined_up(me: &Body, o: &Body, crowd: &Crowd) -> bool {
    if !me.easy {
        return false;
    }
    let (goal, near) = match me.go {
        Go::To(goal, near) => (goal, near),
        // Those who follow the same friend.
        Go::Near(who, _) => return o.team == me.team && !me.hunts && o.walk.there && matches!(o.walk.of, Go::Near(x, _) if x == who),
        _ => return false,
    };
    let left = me.at.dist(goal);
    // Somebody just stands on the place.
    if left <= near + me.radius + o.radius && o.at.dist(goal) < o.radius {
        return true;
    }
    let same = o.walk.there && o.player == me.player && o.walk.place.is_some_and(|p| p.dist(goal) < ONE);
    same && (left <= crowd.radius(me, goal) + me.radius / 2 || (me.walk.stuck > HZ && left < 8 * ONE))
}

/// Looks where it goes, turning a third of the way each tick.
fn turn(b: &mut Body, to: Pos) {
    let d = b.at.dist(to);
    if d < 8 {
        return;
    }
    let f = Pos::default().dist(b.face).max(1);
    let unit = |v: i32, len: i32| (i64::from(v) * 1024 / i64::from(len)) as i32;
    let (fx, fy) = (unit(b.face.x, f), unit(b.face.y, f));
    let (tx, ty) = (unit(to.x - b.at.x, d), unit(to.y - b.at.y, d));
    let (mut x, mut y) = (fx + (tx - fx) * 2 / 5, fy + (ty - fy) * 2 / 5);
    if fx * tx + fy * ty < -900_000 {
        // Right about: over one side.
        (x, y) = (fx - fy, fy + fx);
    }
    b.face = Pos { x, y };
    if x == 0 && y == 0 {
        b.face = Pos { x: tx, y: ty };
    }
}

/// How easily `a` is moved by `b`.
fn gives(a: &Body, b: &Body) -> i64 {
    let mood = match a.mood {
        Mood::Fixed | Mood::Ghost => 0,
        Mood::Busy => 1,
        Mood::Idle => 9,
        Mood::Moving => 3,
    };
    if a.team != b.team && a.mood != Mood::Moving && b.mood == Mood::Moving {
        return 0;
    }
    if a.pace == 0 && !a.air && mood > 1 {
        // Held ones hardly move, either.
        return 1;
    }
    mood
}

fn push(w: &World, atlas: &Atlas, all: &mut [Body], near: &Near) {
    let now = w.tick;
    let size = Pos { x: i32::from(w.map.wide) * ONE - 1, y: i32::from(w.map.high) * ONE - 1 };
    for i in 0..all.len() {
        for &j in near.of(i) {
            let j = j as usize;
            if j < i {
                continue;
            }
            let (a, b) = (&all[i], &all[j]);
            let keep = apart(a, b, now);
            let d2 = a.at.dist2(b.at);
            if keep == 0 || d2 >= i64::from(keep) * i64::from(keep) {
                continue;
            }
            let (mut ga, mut gb) = (gives(a, b) * i64::from(b.radius), gives(b, a) * i64::from(a.radius));
            // Two who hold their places, but the same one.
            if ga + gb == 0 && a.pace > 0 && b.pace > 0 {
                (ga, gb) = (1, 1);
            }
            if ga + gb == 0 {
                continue;
            }
            let d = d2.isqrt() as i32;
            let (mut nx, mut ny) = if d > 0 {
                ((b.at.x - a.at.x) * 1024 / d, (b.at.y - a.at.y) * 1024 / d)
            } else {
                let (x, y) = crate::atlas::DIRS[(a.id.0.wrapping_add(b.id.0.wrapping_mul(3)) % 8) as usize];
                (x * 1024, y * 1024)
            };
            if a.mood == b.mood {
                // A little aside, or a row would push only along itself.
                let s = if (a.id.0 ^ b.id.0) & 1 == 0 { 3 } else { -3 };
                (nx, ny) = (nx - ny / s, ny + nx / s);
            }
            // Who stands idle in the way of a friend steps to the side, not on before him.
            if a.team == b.team
                && let Some((v, sign)) = match (a.mood, b.mood) {
                    (Mood::Moving, Mood::Idle) => Some((Pos { x: a.walk.way.x - a.at.x, y: a.walk.way.y - a.at.y }, 1)),
                    (Mood::Idle, Mood::Moving) => Some((Pos { x: b.walk.way.x - b.at.x, y: b.walk.way.y - b.at.y }, -1)),
                    _ => None,
                }
            {
                let len = Pos::default().dist(v).max(1);
                let (vx, vy) = (v.x * 1024 / len, v.y * 1024 / len);
                // Which side of the way it is on.
                let cross = (vx * ny - vy * nx) / 1024 * sign;
                let s = if cross >= 0 { sign } else { -sign };
                (nx, ny) = (nx / 3 - vy * s * 2 / 3, ny / 3 + vx * s * 2 / 3);
            }
            let deep = (i64::from(keep - d) + 1).min(i64::from(2 * PUSH));
            let mut part_a = deep * ga / (ga + gb);
            let part_b = deep * gb / (ga + gb);
            let by = |part: i64| (part.min(i64::from(PUSH)) as i32 * nx / 1024, part.min(i64::from(PUSH)) as i32 * ny / 1024);
            let (x, y) = by(part_b);
            if !shift(atlas, &mut all[j], x, y, size) && ga > 0 {
                // With its back to the wall: the other one has to go.
                part_a = deep;
            }
            let (x, y) = by(part_a);
            if !shift(atlas, &mut all[i], -x, -y, size) && gb > 0 {
                let (x, y) = by(deep - part_b);
                shift(atlas, &mut all[j], x, y, size);
            }
        }
    }
}

/// Moves it if the ground allows, else along the wall. False when it could not at all.
fn shift(atlas: &Atlas, b: &mut Body, x: i32, y: i32, size: Pos) -> bool {
    if x == 0 && y == 0 {
        return true;
    }
    let full = Pos { x: b.at.x + x, y: b.at.y + y };
    if b.air {
        b.at = Pos { x: full.x.clamp(0, size.x), y: full.y.clamp(0, size.y) };
        return true;
    }
    let Some(g) = b.footing(atlas) else { return false };
    let t = b.at.tile();
    for p in [full, Pos { x: full.x, y: b.at.y }, Pos { x: b.at.x, y: full.y }] {
        if p != b.at && g.free(t, p) {
            b.at = p;
            return true;
        }
    }
    false
}

/// After everything: off the walls, and what is left to go.
pub fn settle(atlas: &Atlas, now: u32, all: &mut [Body]) {
    for b in all.iter_mut() {
        if !b.air
            && b.mood != Mood::Ghost
            && b.mood != Mood::Fixed
            && let Some(g) = b.footing(atlas)
            && atlas.is_open(b.at.tile(), b.moves)
            && !g.free(b.at.tile(), b.at)
        {
            b.at = b.at.toward(g.snug(b.at), PUSH);
        }
        if !b.wants || b.walk.there {
            continue;
        }
        let left = b.walk.rest.saturating_add(b.at.dist(b.walk.way));
        // After somebody who runs away there is always the same way left. To and fro behind a crowd is no chase.
        let nearer = b.from.dist(b.walk.way) - b.at.dist(b.walk.way);
        let chase = matches!(b.go, Go::Near(..)) && b.walk.size == (0, 0) && nearer * 2 > b.pace;
        if left.saturating_add(TOUCH / 4) < b.walk.best || chase {
            b.walk.best = left;
            b.walk.stuck = 0;
        } else {
            b.walk.stuck += 1;
            if b.walk.stuck >= STUCK && b.walk.stuck.is_multiple_of(STUCK) {
                b.walk.slips = now + SLIP;
                b.walk.side = -b.walk.side;
            }
            // Round an enemy's building there is nothing to go through to: only on the march.
            if b.walk.stuck.is_multiple_of(LOCKED) && !(b.walk.direct && matches!(b.go, Go::Near(..))) {
                b.walk.through = now + THROUGH;
            }
        }
    }
}
