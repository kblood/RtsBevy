//! Brine: a Siphon plants itself beside a crystal and is a Reef from then on, until the crystal is used up.

use crate::{board::*, *};

/// What a Reef draws, and how often.
const DRAUGHT: i32 = 8;
const EVERY: u32 = 100;
/// Percent of its health a Reef begins with; the rest grows.
const SEEDLING: i32 = 40;
/// If the rules give a Reef no time of its own.
const GROWS: u32 = secs(8);

pub fn siphon(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, out: &mut Vec<Event>) {
    let Some(u) = w.units.get(id) else { return };
    let Some(Order::Harvest(f)) = u.order().copied() else {
        // It carries nothing, neither salt nor scrap.
        refuse(w, id, Refusal::Target, out);
        return give_up(w, board, id);
    };
    if u.orders.len() > 1 {
        // Planting itself is the last thing it does.
        return give_up(w, board, id);
    }
    if u.harvest.field != Some(f) || u.harvest.near.is_none() {
        // Vents are not for snails.
        let good = w.fields.get(f).map(|x| x.good);
        let to = if good == Some(Good::Salt) { board.settle(w, id, f, AT_CRYSTAL) } else { None };
        return match to.or_else(|| board.next(w, id, None, NEXT, AT_CRYSTAL)) {
            Some(n) => go_to_field(w, board, id, n),
            None => {
                refuse(w, id, if good == Some(Good::Glow) { Refusal::Target } else { Refusal::Place }, out);
                give_up(w, board, id);
            }
        };
    }
    let Some(field) = w.fields.get(f).filter(|x| x.left > 0) else {
        return match board.next(w, id, None, NEXT, AT_CRYSTAL) {
            Some(n) => go_to_field(w, board, id, n),
            None => give_up(w, board, id),
        };
    };
    let crystal = field.middle();
    let spot = u.harvest.spot.filter(|s| is_free(w, field.at, s.tile()));
    let Some(spot) = spot.or_else(|| free_side(w, board, id, field.at, u.at)) else {
        return elsewhere(w, board, id, f, AT_CRYSTAL);
    };
    if lost(u, Go::To(spot, ONE / 4)) {
        return elsewhere(w, board, id, f, AT_CRYSTAL);
    }
    let (there, player) = (u.at.dist(spot) <= ONE / 2, u.player);
    let share = 100 * u.hp / rules.most_hp(u).max(1);
    let Some(u) = w.units.get_mut(id) else { return };
    u.harvest.spot = Some(spot);
    if !there {
        u.go = Go::To(spot, ONE / 4);
        return;
    }
    let Some(reef) = board.reef else { return };
    u.gone = Some(Gone::Used);
    let face = Pos { x: crystal.x - spot.x, y: crystal.y - spot.y };
    let hp = (SEEDLING * share / 100).max(5);
    w.ask_unit(NewUnit { face, hp, orders: vec![Order::Harvest(f)], ..NewUnit::of(reef, player, spot) });
}

/// The tiles round a crystal where a Reef can stand. Neither wet ground nor `keep_free` matter to it.
fn sides(w: &World, crystal: Tile) -> impl Iterator<Item = Tile> {
    let (x, y) = (i32::from(crystal.x), i32::from(crystal.y));
    [(0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (1, -1), (-1, -1), (-1, 1)].into_iter().filter_map(move |(dx, dy)| w.map.at(x + dx, y + dy))
}
fn is_free(w: &World, crystal: Tile, t: Tile) -> bool {
    let level = w.map.get(crystal).map(|c| c.level);
    w.map.walkable(t)
        && w.map.get(t).is_some_and(|c| !c.ramp && Some(c.level) == level)
        && !w.asks.units.iter().any(|n| n.at.tile() == t && !n.orders.is_empty())
}
/// Sides before corners, land before basins, then the nearest that no other Siphon wants.
fn free_side(w: &World, board: &Board, id: UnitId, crystal: Tile, from: Pos) -> Option<Pos> {
    sides(w, crystal)
        .filter(|t| is_free(w, crystal, *t))
        .filter(|t| !board.spots.iter().any(|(o, at)| *o != id && at.tile() == *t && w.units.get(*o).is_some_and(|o| o.gone.is_none())))
        .min_by_key(|t| (!t.touches(crystal), w.map[*t].ground == Ground::Basin, t.middle().dist2(from), *t))
        .map(Tile::middle)
}

pub fn reef(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    match u.gone {
        // Torn down by its player: the Siphon pulls itself out again.
        Some(Gone::Used) => return comes_out(w, rules, id),
        Some(Gone::Killed(_)) => return,
        None if !u.finished() => return,
        None => {}
    }
    let Some(f) = u.harvest.field else {
        let to = match u.order() {
            Some(Order::Harvest(f)) => Some(*f),
            // One that was put on the map with the level.
            _ => w
                .fields
                .iter()
                .find(|(f, x)| x.good == Good::Salt && x.middle().dist(u.at) < 2 * ONE && board.others(u, *f) < AT_CRYSTAL)
                .map(|x| x.0),
        };
        let planted = !u.orders.is_empty();
        let Some(u) = w.units.get_mut(id) else { return };
        u.harvest.field = to;
        u.orders.clear();
        if planted {
            out.push(Event::Placed { unit: id, kind: u.kind, player: u.player, at: u.at });
        }
        return;
    };
    let grows = match rules.kind(u.kind).time {
        0 => GROWS,
        t => t,
    };
    let (age, most) = (tick.saturating_sub(u.born), rules.most_hp(u));
    if w.fields.get(f).is_none_or(|x| x.left <= 0) {
        if let Some(u) = w.units.get_mut(id) {
            u.gone = Some(Gone::Used);
        }
        board.add(f, -1);
        return comes_out(w, rules, id);
    }
    let Some(u) = w.units.get_mut(id) else { return };
    if age < grows {
        u.play(Clip::Build, tick);
        u.harvest.until = u.born + grows + EVERY;
        if age.is_multiple_of(HZ) && age > 0 {
            let more = most * (100 - SEEDLING) / 100 * HZ as i32 / grows.max(HZ) as i32 + 1;
            w.asks.heal.push((id, more));
        }
        return;
    }
    u.harvest.working = true;
    u.play(Clip::Work, tick);
    if u.harvest.until > tick {
        return;
    }
    u.harvest.until = tick + EVERY;
    let (player, at) = (u.player, u.at);
    let much = take(w, f, DRAUGHT, out);
    earn(w, player, Good::Salt, much, at, out);
}
fn comes_out(w: &mut World, rules: &Rules, id: UnitId) {
    let Some(u) = w.units.get(id) else { return };
    let kind = rules.worker_of(People::Brine);
    let hp = (100 * u.hp / rules.most_hp(u).max(1)).clamp(10, 100);
    let siphon = NewUnit { face: u.face, hp, ..NewUnit::of(kind, u.player, u.at) };
    w.ask_unit(siphon);
}
