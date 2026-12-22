//! Eggs are laid at any time and wait for the sea: all that are ripe hatch together at high tide.

use crate::beasts::way;
use sg_contract::*;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    let high = w.tide.high;
    let pools: Vec<UnitId> =
        w.units.iter().filter(|(_, u)| !u.brine.eggs.is_empty() && u.here() && u.finished()).map(|r| r.0).collect();
    for id in pools {
        let Some(pool) = w.units.get_mut(id) else { continue };
        // A Siphon doesn't wait for the tide: without workers nobody could ever catch up.
        let ripe: Vec<(KindId, u32)> = pool.brine.eggs.extract_if(.., |e| e.1 <= now && (high || rules.kind(e.0).worker)).collect();
        if ripe.is_empty() {
            continue;
        }
        pool.play_again(Clip::Work, now);
        let (player, at, base) = (pool.player, pool.at, pool.base.clone());
        let size = rules.kind(pool.kind).size.unwrap_or((1, 1));
        let brood: Vec<KindId> =
            ripe.iter().flat_map(|e| std::iter::repeat_n(e.0, usize::from(rules.kind(e.0).brood.max(1)))).collect();
        let to = match (base.rally, base.rally_field.and_then(|f| w.fields.get(f))) {
            (_, Some(f)) => Some(f.middle()),
            (Some(Target::Place(p)), _) => Some(p),
            (Some(Target::Unit(u)), _) => w.units.get(u).map(|u| u.at),
            _ => None,
        };
        // Beside each other, on the side they will go to; and a place for each at the end of the way, too.
        let door = spots(&w.map, &w.covered(at, size), brood.len(), to.unwrap_or(Pos { x: at.x, y: at.y + 9 * ONE }));
        let goals = match base.rally {
            Some(Target::Place(p)) if w.map.holds(p.tile()) => spots(&w.map, &[p.tile()], brood.len(), p),
            _ => Vec::new(),
        };
        out.push(Event::Hatched { player, at, much: brood.len().min(255) as u8 });
        for (i, kind) in brood.into_iter().enumerate() {
            let k = rules.kind(kind);
            // Those who swim or fly find room there as well as those on foot.
            let place = door.get(i).copied().unwrap_or(at);
            let order = match (base.rally, base.rally_field) {
                (_, Some(f)) if k.worker => Some(Order::Harvest(f)),
                (Some(Target::Place(p)), _) => {
                    let p = goals.get(i).copied().unwrap_or(p);
                    Some(if k.weapons.is_empty() { Order::Move(p) } else { Order::AttackMove(p) })
                }
                (Some(Target::Unit(u)), _) => w.units.get(u).map(|to| match rules.kind(to.kind).holds {
                    _ if w.enemies(player, to.player) => Order::Attack(u),
                    0 => Order::Follow(u),
                    _ => Order::Board(u),
                }),
                _ => None,
            };
            w.ask_unit(NewUnit { face: way(at, place), orders: order.into_iter().collect(), ..NewUnit::of(kind, player, place) });
        }
    }
}

/// So many free tiles nearest to `from` that one can walk to from there; those towards `to` first.
fn spots(map: &Map, from: &[Tile], much: usize, to: Pos) -> Vec<Pos> {
    let mut seen: Vec<bool> = vec![false; map.cells.len()];
    let mut row: Vec<Tile> = from.to_vec();
    for t in from {
        seen[map.nr(*t)] = true;
    }
    let mut found: Vec<Tile> = Vec::new();
    if let [one] = from
        && map.walkable(*one)
    {
        found.push(*one);
    }
    let mut next = 0;
    // A few more than needed, to choose from.
    while next < row.len() && found.len() < much * 2 + 6 {
        let t = row[next];
        next += 1;
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            let Some(n) = map.at(i32::from(t.x) + dx, i32::from(t.y) + dy) else { continue };
            let nr = map.nr(n);
            // From inside the building every side is a door, as long as the floor is level.
            let open = map.joined(t, n) || (next <= from.len() && map.walkable(n) && map[n].level == map[t].level);
            if !seen[nr] && open {
                seen[nr] = true;
                row.push(n);
                found.push(n);
            }
        }
    }
    found.sort_by_key(|t| t.middle().dist2(to));
    found.into_iter().take(much).map(Tile::middle).collect()
}
