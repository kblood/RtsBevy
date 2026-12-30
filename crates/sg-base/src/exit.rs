//! Where new ones come out and what they do first.

use sg_contract::*;

/// Rings of tiles round a building that are searched for a free one.
const RINGS: i32 = 4;
/// A corner with fewer tiles than this is a trap between buildings, not a way out.
const ROOMY: usize = 40;
/// So many places are looked at closely.
const TRIES: usize = 10;

/// The free tile beside building `b` nearest to where its new ones go. `taken`: those already given away in this tick.
pub fn way_out(w: &World, rules: &Rules, b: &Unit, kind: KindId, taken: &[Tile]) -> Option<Tile> {
    let size = rules.kind(b.kind).size?;
    let k = rules.kind(kind);
    let moves = if k.flies { Moves::Flies } else { k.moves };
    let mid = tile_of_middle(b.at, size);
    let level = w.map.get(mid)?.level;
    // Without a rally, new ones go towards the middle of the map: a half turn of the map turns the way out too.
    let centre = Pos { x: i32::from(w.map.wide) * ONE / 2, y: i32::from(w.map.high) * ONE / 2 };
    let aim = rally_at(w, b).unwrap_or(centre);
    let busy: Vec<(Pos, i32)> = w
        .around(b.at, i32::from(size.0.max(size.1)) * ONE / 2 + RINGS * ONE)
        .iter()
        .filter_map(|id| w.units.get(*id))
        .filter(|u| rules.kind(u.kind).flies == k.flies)
        .map(|u| (u.at, u.radius))
        .collect();
    let (x0, y0) = (i32::from(mid.x) - i32::from(size.0) / 2, i32::from(mid.y) - i32::from(size.1) / 2);
    let (x1, y1) = (x0 + i32::from(size.0) - 1, y0 + i32::from(size.1) - 1);
    // The large ones need a step more.
    let first = if k.radius > ONE * 6 / 10 { 2 } else { 1 };
    // Ties on the way are broken by the side of the line from the building to the aim: a half turn keeps that side, while the
    // tile order would send the two sides of a half-turned map to tiles that are each other's turned twins.
    let mut found: Vec<(i32, i64, Tile)> = Vec::new();
    let (dx, dy) = (i64::from(aim.x - b.at.x), i64::from(aim.y - b.at.y));
    for y in y0 - RINGS..=y1 + RINGS {
        for x in x0 - RINGS..=x1 + RINGS {
            let ring = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
            let Some(t) = w.map.at(x, y).filter(|t| ring >= first && !taken.contains(t) && w.map.open_to(*t, moves)) else { continue };
            let c = &w.map[t];
            let same = c.level == level || (c.ramp && c.level + 1 == level);
            if !same && matches!(moves, Moves::Foot | Moves::Swims) {
                continue;
            }
            let at = t.middle();
            let full = busy.iter().any(|(p, r)| at.dist(*p) < r + k.radius);
            let (vx, vy) = (i64::from(at.x - b.at.x), i64::from(at.y - b.at.y));
            found.push((at.dist(aim) + (ring - first) * 2 * ONE + if full { 3 * ONE } else { 0 }, dx * vy - dy * vx, t));
        }
    }
    found.sort_unstable();
    let good = found.iter().take(TRIES).find(|(_, _, t)| moves == Moves::Flies || roomy(&w.map, *t, moves));
    good.or(found.first()).map(|f| f.2)
}
/// Does one get away from here?
fn roomy(map: &Map, from: Tile, moves: Moves) -> bool {
    let mut seen = vec![from];
    let mut next = 0;
    while let Some(t) = seen.get(next).copied() {
        next += 1;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            if let Some(n) = map.at(i32::from(t.x) + dx, i32::from(t.y) + dy)
                && !seen.contains(&n)
                && map.joined_for(t, n, moves)
            {
                seen.push(n);
            }
        }
        if seen.len() >= ROOMY {
            return true;
        }
    }
    false
}

/// The place new ones go to.
fn rally_at(w: &World, b: &Unit) -> Option<Pos> {
    if let Some(f) = b.base.rally_field.and_then(|f| w.fields.get(f)) {
        return Some(f.middle());
    }
    match b.base.rally? {
        Target::None => None,
        Target::Place(p) => Some(p),
        Target::Unit(u) => w.units.get(u).filter(|u| u.here()).map(|u| u.at),
    }
}

/// What someone new from `b` does first: workers to work at a rallied field, others to the rally point, into a rallied transport, after a
/// rallied friend. Without a rally: nothing (workers find salt by themselves).
pub fn marching_orders(w: &World, rules: &Rules, b: &Unit, kind: KindId) -> Vec<Order> {
    let k = rules.kind(kind);
    // Fighters look round on the way, so nobody walks into an attack on the base with the gun on the back.
    let go = |p: Pos| if k.weapons.is_empty() || k.worker { Order::Move(p) } else { Order::AttackMove(p) };
    if let Some(id) = b.base.rally_field {
        return match w.fields.get(id) {
            Some(f) if k.worker && f.left > 0 => vec![Order::Harvest(id)],
            // Nobody else should stand between the salt.
            Some(f) if !k.worker => vec![go(f.middle().toward(b.at, 2 * ONE))],
            _ => Vec::new(),
        };
    }
    match b.base.rally {
        Some(Target::Place(p)) => vec![go(p)],
        Some(Target::Unit(id)) => {
            let Some(u) = w.units.get(id).filter(|u| u.here() && u.at != b.at) else { return Vec::new() };
            let other = rules.kind(u.kind);
            // A foe is attacked as the fight lane does it: in sight, or to where it was last seen. Its place now is not ours to know.
            if w.enemies(b.player, u.player) {
                return vec![Order::Attack(id)];
            }
            let load: u32 = u.cargo.iter().filter_map(|c| w.units.get(*c)).map(|c| u32::from(rules.kind(c.kind).bulk)).sum();
            if u.player == b.player && other.holds > 0 && !k.flies && load + u32::from(k.bulk) <= u32::from(other.holds) {
                vec![Order::Board(id)]
            } else if other.size.is_some() {
                vec![go(u.at.toward(b.at, u.radius + ONE))]
            } else {
                vec![Order::Follow(id)]
            }
        }
        _ => Vec::new(),
    }
}
