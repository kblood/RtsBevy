//! Vitrine: the Gleaner stands and burns. Salt flies home at once, when a Great Lens or a Mirror is near enough.

use crate::{board::*, mule::look_at, *};

/// From the Gleaner to the middle of the crystal.
pub const BEAM: i32 = 4 * ONE;
/// From the Gleaner to the edge of the Great Lens or Mirror.
pub const SENDS: i32 = 9 * ONE;
/// What one burst brings, and how long it takes.
const BURST: i32 = 4;
const BURNS: u32 = 60;
/// A third beam at the same crystal is so many times slower.
const CROWDED: u32 = 3;
/// Beside a Still, from edge to edge.
const WARMS: i32 = ONE;
/// So many seconds it waits beside a crystal without a home in reach.
const WAITS: u8 = 20;
/// Room between two Gleaners.
const APART: i32 = ONE * 3 / 4;

/// Sixteen directions, `ONE` long.
const ROUND: [(i32, i32); 16] = [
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

pub fn step(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, out: &mut Vec<Event>) {
    let Some(u) = w.units.get(id) else { return };
    let Some(Order::Harvest(f)) = u.order().copied() else {
        refuse(w, id, Refusal::Target, out);
        return give_up(w, board, id);
    };
    let good = w.fields.get(f).filter(|x| x.left > 0).map(|x| x.good);
    if good == Some(Good::Glow) {
        return still(w, rules, board, id, f);
    }
    if good.is_none() || u.harvest.field != Some(f) || u.harvest.near.is_none() {
        let to = good.and_then(|_| board.settle(w, id, f, AT_CRYSTAL + 1));
        let Some(n) = to.or_else(|| board.next(w, id, None, NEXT, AT_CRYSTAL)) else {
            return give_up(w, board, id);
        };
        go_to_field(w, board, id, n);
        // Neither Lens nor Mirror near: said once, then it goes and waits for one.
        if let (Some(u), Some(x)) = (w.units.get(id), w.fields.get(n))
            && place(w, board, id, u, x.middle()).is_none()
        {
            refuse(w, id, Refusal::Reach, out);
        }
        return;
    }
    burn(w, board, id, f, out);
}

fn burn(w: &mut World, board: &mut Board, id: UnitId, f: FieldId, out: &mut Vec<Event>) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let Some(crystal) = w.fields.get(f).map(Field::middle) else { return };
    let home = home_from(board, u.player, u.at, u.harvest.home).filter(|_| u.at.dist(crystal) <= BEAM + SLACK);
    // It walks to its place first, so that the next ones find room, but works on the way when it can't get on.
    let on_way = u.harvest.spot.is_some_and(|s| u.at.dist(s) > ONE / 2) && u.walk.stuck < HZ;
    let Some((h, _)) = home.filter(|_| !on_way || u.harvest.working) else {
        return find_place(w, board, id, f, crystal);
    };
    // Two beams are all a crystal can take in earnest. The third looks for another one, and burns slowly while there is none.
    let third = board.at_work.iter().filter(|a| a.1 == f && a.0 < id).count() >= AT_CRYSTAL as usize;
    if third
        && (!u.harvest.working || u.harvest.until <= tick)
        && let Some(n) = board.next(w, id, Some(crystal), NEXT, AT_CRYSTAL)
        && n != f
    {
        return go_to_field(w, board, id, n);
    }
    let quick = u.has(Affliction::Overtime, tick);
    let burns = if quick { BURNS / 2 } else { BURNS } * if third { CROWDED } else { 1 };
    let Some(u) = w.units.get_mut(id) else { return };
    u.go = Go::Stay;
    u.harvest.home = Some(h);
    look_at(u, crystal);
    u.play(Clip::Work, tick);
    if !u.harvest.working {
        (u.harvest.working, u.harvest.until, u.harvest.fails) = (true, tick + burns, 0);
        return board.starts(id, f);
    }
    if u.harvest.until <= tick {
        u.harvest.until = tick + burns;
        let (player, at) = (u.player, w.units.get(h).map_or(crystal, |h| h.at));
        let much = take(w, f, BURST, out);
        earn(w, player, Good::Salt, much, at, out);
        if w.units.get(id).is_some_and(|u| u.orders.len() > 1) {
            give_up(w, board, id);
        }
    }
}
/// Where the salt goes from `at`: the old home while it is in reach, else the nearest.
fn home_from(board: &Board, player: PlayerId, at: Pos, old: Option<UnitId>) -> Option<(UnitId, i32)> {
    board
        .homes
        .iter()
        .filter(|h| h.player == player)
        .map(|h| (h.id, at.dist(h.at) - h.half))
        .filter(|h| h.1 <= SENDS + SLACK)
        .min_by_key(|h| (Some(h.0) != old, h.1, h.0))
}
fn find_place(w: &mut World, board: &mut Board, id: UnitId, f: FieldId, crystal: Pos) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    if u.harvest.spot.is_some_and(|s| lost(u, Go::To(s, ONE / 4))) {
        return elsewhere(w, board, id, f, AT_CRYSTAL + 1);
    }
    // The way there is known; only look again now and then whether it still makes sense.
    let slow = (tick + id.0).is_multiple_of(HZ);
    let spot = if u.harvest.spot.is_some() && !slow { u.harvest.spot } else { place(w, board, id, u, crystal) };
    let Some(u) = w.units.get_mut(id) else { return };
    u.harvest.working = false;
    // Without a Mirror it waits beside the crystal until somebody puts one there.
    u.go = spot.map_or(Go::To(crystal, 3 * ONE), |s| Go::To(s, ONE / 4));
    u.harvest.spot = spot;
    // Nobody came with a Mirror: it is free for other work.
    let mut tired = false;
    if spot.is_none() && slow && u.at.dist(crystal) <= BEAM {
        u.harvest.fails += 1;
        tired = u.harvest.fails >= WAITS;
    }
    if tired {
        (u.harvest.fails, u.harvest.avoid) = (0, Some((f, tick + AVOID)));
    }
    board.stops(id);
    board.spots.retain(|s| s.0 != id);
    if tired {
        return give_up(w, board, id);
    }
    if let Some(s) = spot {
        board.spots.push((id, s));
    }
}
/// The nearest free place from which both the crystal and a home are in reach.
fn place(w: &World, board: &Board, id: UnitId, u: &Unit, crystal: Pos) -> Option<Pos> {
    let level = w.map.get(crystal.tile())?.level;
    let fits = |at: Pos| {
        at.x > 0
            && at.y > 0
            && w.map.walkable(at.tile())
            && w.map.get(at.tile()).is_some_and(|c| c.level == level && !c.ramp)
            && at.dist(crystal) <= BEAM
            && board.homes.iter().any(|h| h.player == u.player && at.dist(h.at) - h.half <= SENDS)
            && !board.spots.iter().any(|(o, s)| *o != id && s.dist(at) < APART)
    };
    // The old one stays the best as long as it fits: no dancing.
    if let Some(s) = u.harvest.spot.filter(|s| fits(*s)) {
        return Some(s);
    }
    let rings = [3 * ONE, 2 * ONE, BEAM - ONE / 8];
    let round = rings.iter().flat_map(|r| ROUND.iter().map(move |(x, y)| Pos { x: crystal.x + x * r / ONE, y: crystal.y + y * r / ONE }));
    std::iter::once(u.at).chain(round).filter(|at| fits(*at)).min_by_key(|at| (at.dist2(u.at), at.x, at.y))
}

/// Its light on a Still doubles what comes out.
fn still(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId, f: FieldId) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let s = w.fields.get(f).and_then(|x| x.used_by);
    let ours = s.and_then(|s| w.units.get(s)).filter(|s| s.player == u.player && s.gone.is_none());
    let crowded = board.others(u, f) >= 1 && !u.harvest.working;
    let (Some(s), Some(b), false) = (s, ours, crowded) else {
        return match board.next(w, id, w.fields.get(f).map(Field::middle), HOME_LAND, AT_CRYSTAL) {
            Some(n) => go_to_field(w, board, id, n),
            None => give_up(w, board, id),
        };
    };
    if u.harvest.field != Some(f) {
        return go_to_field(w, board, id, f);
    }
    let (there, runs, at) = (gap(rules, u, b) <= WARMS + SLACK, b.finished(), b.at);
    if !there && u.walk.stuck > GIVE_UP {
        return elsewhere(w, board, id, f, AT_CRYSTAL);
    }
    let Some(u) = w.units.get_mut(id) else { return };
    (u.harvest.home, u.harvest.working) = (Some(s), there && runs);
    u.go = if there { Go::Stay } else { Go::Near(s, WARMS) };
    if u.harvest.working {
        look_at(u, at);
        u.play(Clip::Work, tick);
    }
}
