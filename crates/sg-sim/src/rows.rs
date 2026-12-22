//! A group doesn't go to a point: each gets a place in rows across the way, blades in front, the far-reaching behind.

use sg_contract::*;

/// Between neighbours, from edge to edge.
const AIR: i32 = ONE / 5;

/// The place of an order that is spread.
fn place(o: &Order) -> Option<Pos> {
    match o {
        Order::Move(p) | Order::AttackMove(p) | Order::Patrol(_, p) => Some(*p),
        _ => None,
    }
}
fn moved(o: Order, to: Pos, from: Pos) -> Order {
    match o {
        Order::Move(_) => Order::Move(to),
        Order::AttackMove(_) => Order::AttackMove(to),
        Order::Patrol(a, _) => Order::Patrol(from_of(a, from), to),
        o => o,
    }
}
/// The other end of a patrol keeps the shape, too, unless it is far from where they are.
fn from_of(a: Pos, own: Pos) -> Pos {
    if a.dist(own) < 8 * ONE { own } else { a }
}

struct Man {
    nr: usize,
    at: Pos,
    radius: i32,
    moves: Moves,
    /// 0 stands in front.
    rank: u8,
    slot: (i32, i32),
}

pub fn spread(w: &World, rules: &Rules, got: &mut [(UnitId, Order)]) {
    // Those with the same place are one group; flyers are above and need no place of the others.
    let mut goals: Vec<(Pos, bool)> = Vec::new();
    let key = |(id, o): &(UnitId, Order)| Some((place(o)?, rules.kind(w.units.get(*id)?.kind).flies));
    for g in got.iter().filter_map(key) {
        if !goals.contains(&g) {
            goals.push(g);
        }
    }
    for goal in goals {
        let mut men: Vec<Man> = Vec::new();
        for (nr, one) in got.iter().enumerate().filter(|(_, x)| key(x) == Some(goal)) {
            let Some(u) = w.units.get(one.0) else { continue };
            let k = rules.kind(u.kind);
            let reach = k.weapons.iter().map(|x| x.reach).max();
            let rank = match reach {
                Some(r) if r <= 3 * ONE / 2 => 0,
                Some(r) if r <= 6 * ONE => 1,
                _ => 2,
            };
            men.push(Man { nr, at: u.at, radius: u.radius.max(k.radius).max(ONE / 8), moves: k.moves, rank, slot: (0, 0) });
        }
        if men.len() < 2 {
            continue;
        }
        let goal = goal.0;
        line_up(&mut men, goal);
        for m in &men {
            let to = free(w, goal, m);
            let from = got[m.nr].1;
            got[m.nr].1 = moved(from, to, m.at);
        }
    }
}

/// Gives each its `slot`: how far to the right and how far behind the goal, in parts.
fn line_up(men: &mut [Man], goal: Pos) {
    let n = men.len() as i64;
    let mid = Pos {
        x: (men.iter().map(|m| i64::from(m.at.x)).sum::<i64>() / n) as i32,
        y: (men.iter().map(|m| i64::from(m.at.y)).sum::<i64>() / n) as i32,
    };
    let (mut dx, mut dy, mut d) = (goal.x - mid.x, goal.y - mid.y, mid.dist(goal));
    if d < ONE {
        (dx, dy, d) = (0, -ONE, ONE);
    }
    let along = |x: i32, y: i32, ax: i32, ay: i32| ((i64::from(x) * i64::from(ax) + i64::from(y) * i64::from(ay)) / i64::from(d)) as i32;
    let side = |p: Pos| along(p.x - mid.x, p.y - mid.y, -dy, dx);
    men.sort_by_key(|m| (m.rank, m.nr));
    // Twice as wide as deep.
    let room: i64 = men.iter().map(|m| i64::from(2 * m.radius + AIR).pow(2)).sum();
    let wide = ((2 * room).isqrt() as i32).max(1);
    let mut rows: Vec<(i32, i32)> = Vec::new();
    let (mut first, mut depth) = (0, 0);
    while first < men.len() {
        let (mut last, mut sum, mut thick) = (first, 0, 0);
        while last < men.len() && (last == first || sum + 2 * men[last].radius <= wide) {
            sum += 2 * men[last].radius + AIR;
            thick = thick.max(2 * men[last].radius + AIR);
            last += 1;
        }
        let row = &mut men[first..last];
        // Nobody crosses his neighbour's way.
        row.sort_by_key(|m| (side(m.at), m.nr));
        let mut right = -sum / 2;
        for m in row {
            m.slot = (right + m.radius + AIR / 2, depth + thick / 2);
            right += 2 * m.radius + AIR;
        }
        rows.push((depth, thick));
        depth += thick;
        first = last;
    }
    for m in men {
        let (right, back) = (m.slot.0, m.slot.1 - depth / 2);
        // `right` along (-dy, dx), `back` against the way.
        m.slot = (along(right, -back, -dy, dx), along(right, -back, dx, dy));
    }
}
/// The place itself, or, where that is a wall or another level, nearer to the goal.
fn free(w: &World, goal: Pos, m: &Man) -> Pos {
    let most = |n: u8| i32::from(n) * ONE - 1;
    let level = w.map.get(goal.tile()).map(|c| c.level);
    for part in [4, 3, 2, 1] {
        let p = Pos {
            x: (goal.x + m.slot.0 * part / 4).clamp(0, most(w.map.wide.max(1))),
            y: (goal.y + m.slot.1 * part / 4).clamp(0, most(w.map.high.max(1))),
        };
        if m.moves == Moves::Flies {
            return p;
        }
        if w.map.open_to(p.tile(), m.moves) && w.map.get(p.tile()).map(|c| c.level) == level {
            return p;
        }
    }
    goal
}
