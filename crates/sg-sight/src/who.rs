//! Which units are seen by whom.

use crate::{Side, eye::Eye};
use sg_contract::*;

/// After a blow nobody is hidden for so long, and whoever was struck from the dark sees who it was.
const SHOWN: u32 = secs(2);
/// A Lookout must stand still and keep quiet for so long.
const QUIET: u32 = secs(3);
/// Parts in a tick: being nudged by a friend is not walking.
const NUDGE: i32 = ONE / 64;

/// A blow at tick 0 is none at all.
fn struck_within(u: &Unit, now: u32, ticks: u32) -> bool {
    u.fight.last_blow > 0 && u.fight.last_blow + ticks > now
}

/// Sets `hidden`: whether one needs a detector to see it.
pub fn hide(w: &mut World, rules: &Rules) {
    let now = w.tick;
    for (id, u) in w.units.iter_mut() {
        let k = rules.kind(u.kind);
        if !k.hides {
            u.hidden = false;
            continue;
        }
        let quiet = match k.key {
            "angler" => u.set && u.busy_until <= now && u.brine.bite.is_none(),
            "lookout" => {
                let moved = !u.here() || u.at.dist(u.was) > NUDGE;
                let still = w.known.get_mut(usize::from(u.player.0)).map(|k| &mut k.still);
                still.is_some_and(|s| stood(s, id, moved, now) + QUIET <= now) && !struck_within(u, now, QUIET)
            }
            _ => true,
        };
        u.hidden = quiet && u.here() && u.finished() && !struck_within(u, now, SHOWN) && !u.has(Affliction::Revealed, now);
    }
    for k in &mut w.known {
        k.still.retain(|s| w.units.get(s.0).is_some());
    }
}
/// Since when it has stood there.
fn stood(still: &mut Vec<(UnitId, u32)>, id: UnitId, moved: bool, now: u32) -> u32 {
    match still.binary_search_by_key(&id, |s| s.0) {
        Ok(i) => {
            if moved {
                still[i].1 = now;
            }
            still[i].1
        }
        Err(i) => {
            still.insert(i, (id, now));
            now
        }
    }
}

/// Whoever strikes shows itself to those it struck at. For those who shoot out of a transport, the transport does.
pub fn struck(w: &mut World, sides: &[Side]) {
    let now = w.tick;
    for k in &mut w.known {
        k.struck.retain(|s| s.1 > now);
    }
    let mut notes: Vec<(UnitId, usize)> = Vec::new();
    let side_of = |id: UnitId| w.units.get(id).map(|t| t.player);
    for (id, u) in w.units.iter() {
        // Hook, grip and beam go on for a while; so does the light on those who use them.
        let hands = [u.rig.hook, u.brine.grab, u.brine.bite, u.brine.leaping].into_iter().flatten().map(|h| h.0);
        let burnt = u.vit.sweep.iter().filter_map(|s| s.hit.last().copied());
        let mut bits = hands.chain(burnt).filter_map(side_of).fold(0, |b, p| b | p.bit());
        if now > 0 && u.fight.last_blow == now {
            let at = u.fight.target.or(u.fight.blow.map(|b| b.2)).and_then(side_of);
            bits |= at.map_or(0, PlayerId::bit);
            if let Some(Order::AttackGround(p)) = u.order() {
                bits |= sides.iter().filter(|s| s.known(&w.known).sees(&w.map, p.tile())).fold(0, |b, s| b | s.bits);
            }
        }
        if bits != 0 {
            let to = sides.iter().enumerate().filter(|(_, s)| s.bits & bits != 0 && !s.has(u.player));
            notes.extend(to.map(|(nr, _)| (u.inside.unwrap_or(id), nr)));
        }
    }
    for (id, nr) in notes {
        sides[nr].write(&mut w.known, |k| match k.struck.binary_search_by_key(&id, |s| s.0) {
            Ok(i) => k.struck[i].1 = now + SHOWN,
            Err(i) => k.struck.insert(i, (id, now + SHOWN)),
        });
    }
}

/// Sets `seen_by`.
pub fn see(w: &mut World, rules: &Rules, sides: &[Side]) {
    let now = w.tick;
    let everybody = sides.iter().fold(0, |b, s| b | s.bits);
    let finders: Vec<(PlayerId, Eye)> = {
        // A folded Signal Wagon has its dish down.
        let units = w.units.iter().filter(|(_, u)| rules.kind(u.kind).sees_hidden && u.finished() && !u.rig.packed);
        let units = units.filter_map(|(_, u)| Some((u.player, Eye::of(&w.map, rules, u, now)?)));
        units.chain(w.zones.iter().filter_map(|(_, z)| Some((z.player, Eye::of_flare(z, now)?)))).collect()
    };
    let (map, known) = (&w.map, &w.known);
    for (id, u) in w.units.iter_mut() {
        // The fallen are seen by those who saw them fall.
        if u.gone.is_some() {
            continue;
        }
        if u.here() && u.has(Affliction::Revealed, now) {
            u.seen_by = everybody;
            continue;
        }
        u.seen_by = 0;
        for side in sides {
            let sees = side.has(u.player)
                || u.here()
                    && if u.hidden {
                        finders.iter().any(|(p, eye)| side.has(*p) && eye.sees(map, u.at))
                    } else {
                        let k = side.known(known);
                        k.struck.binary_search_by_key(&id, |s| s.0).is_ok() || in_sight(map, k, rules.kind(u.kind).size, u.at)
                    };
            if sees {
                u.seen_by |= side.bits;
            }
        }
    }
}
/// A building is seen when any of its tiles is.
fn in_sight(map: &Map, k: &Known, size: Option<(u8, u8)>, at: Pos) -> bool {
    match size {
        None => k.sees(map, at.tile()),
        Some(size) => footprint(tile_of_middle(at, size), size).filter_map(|(x, y)| map.at(x, y)).any(|t| k.sees(map, t)),
    }
}

/// Buildings of enemies: noted when seen, forgotten when their place is seen without them, or when they are seen driving elsewhere.
pub fn remember(w: &mut World, rules: &Rules, side: &Side) {
    let mut list = std::mem::take(&mut w.known[usize::from(side.first.0)].remembered);
    let stands = |u: &Unit| u.here() && !u.rig.packed && rules.kind(u.kind).size.is_some();
    let seen = |u: &Unit| u.seen_by & side.bits != 0;
    for (id, u) in w.units.iter() {
        if !side.has(u.player) && seen(u) && stands(u) {
            let new = Remembered { unit: id, kind: u.kind, player: u.player, at: u.at };
            match list.binary_search_by_key(&id, |r| r.unit) {
                Ok(i) => list[i] = new,
                Err(i) => list.insert(i, new),
            }
        }
    }
    let known = side.known(&w.known);
    // `known` has lost its list for the moment, not its tiles.
    list.retain(|r| {
        let there = w.units.get(r.unit);
        if there.is_some_and(|u| stands(u) && u.at == r.at) {
            return true;
        }
        !there.is_some_and(|u| u.here() && seen(u)) && !in_sight(&w.map, known, rules.kind(r.kind).size, r.at)
    });
    side.write(&mut w.known, |k| k.remembered.clone_from(&list));
}
