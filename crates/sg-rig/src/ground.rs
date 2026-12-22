//! Where somebody can be put down, and whether it is quiet there.

use sg_contract::*;

/// Eight directions, each about one tile long.
pub const ROUND: [(i32, i32); 8] = [(0, 1024), (724, 724), (1024, 0), (724, -724), (0, -1024), (-724, -724), (-1024, 0), (-724, 724)];

/// `far` parts from `at` in one of the eight directions.
pub fn beside(at: Pos, way: usize, far: i32) -> Pos {
    let (x, y) = ROUND[way % 8];
    Pos { x: at.x + x * far / ONE, y: at.y + y * far / ONE }
}

pub fn in_map(map: &Map, p: Pos) -> bool {
    map.at(p.x.div_euclid(ONE), p.y.div_euclid(ONE)).is_some()
}

/// A free place at about `far` from `at`, looking in direction `way` first, then all round and further away.
/// On the same level as `at` if there is one, so that nobody falls off a cliff or climbs one for nothing.
pub fn spot(map: &Map, at: Pos, way: usize, far: i32, moves: Moves) -> Option<Pos> {
    let level = map.get(at.tile()).filter(|c| c.ground != Ground::Rock).map(|c| c.level);
    let mut other = None;
    for ring in 0..5 {
        for turn in 0..8 {
            let p = beside(at, way + turn, far + ring * ONE * 3 / 4);
            if !in_map(map, p) || !map.open_to(p.tile(), moves) {
                continue;
            }
            if level.is_none_or(|l| map[p.tile()].level == l || map[p.tile()].ramp) {
                return Some(p);
            }
            other = other.or(Some(p));
        }
    }
    other
}

/// No armed enemy that its player can see within `far`.
pub fn calm(w: &World, rules: &Rules, u: &Unit, far: i32) -> bool {
    w.around(u.at, far)
        .into_iter()
        .filter_map(|id| w.units.get(id))
        .all(|e| e.gone.is_some() || !w.enemies(u.player, e.player) || !w.sees(u.player, e) || rules.kind(e.kind).weapons.is_empty())
}
