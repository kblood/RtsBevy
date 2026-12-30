//! Workers without orders: those who are new, or done with building, find salt by themselves. Who was told to stand stays.

use crate::{board::Board, mule::nearest_wreck, *};

/// How often one looks round, and from how far it goes to a main building.
const LOOK: u32 = HZ / 2;
const FROM: i32 = 14 * ONE;

/// Notes who was sent somewhere on purpose.
pub fn wishes(w: &mut World, rules: &Rules) {
    for (_, u) in w.units.iter_mut() {
        if rules.kind(u.kind).worker {
            match u.order() {
                Some(Order::Harvest(_) | Order::Scrap(_) | Order::Return | Order::Build(..) | Order::Help(_) | Order::Mend(_)) => {
                    u.harvest.stays = false;
                }
                Some(Order::Cast(..)) | None => {}
                Some(_) => u.harvest.stays = true,
            }
        }
    }
    let stopped: Vec<UnitId> = w.now.iter().filter(|c| c.what == What::Stop).flat_map(|c| w.own(c)).collect();
    for id in stopped {
        if let Some(u) = w.units.get_mut(id) {
            u.harvest.stays = true;
        }
    }
}

pub fn look(w: &mut World, rules: &Rules, board: &mut Board, id: UnitId) {
    let tick = w.tick;
    let Some(u) = w.units.get(id) else { return };
    if u.harvest.stays || !u.here() || !(tick + id.0).is_multiple_of(LOOK) || tick < u.born + LOOK || tick < u.harvest.until {
        return;
    }
    let (people, player) = (rules.kind(u.kind).people, u.player);
    if people == People::Brine && !spare(w, rules, id) {
        return;
    }
    let from = u.harvest.near.filter(|n| n.dist(u.at) <= FROM).unwrap_or(u.at);
    let Some(home) = board.main(player, from).filter(|h| h.at.dist(from) <= FROM).map(|h| h.at) else { return };
    if u.harvest.load > 0 {
        // Only to a Yard it can get to on foot: a box with no way to its Yard stays where it is (mule.rs).
        if sg_walk::reachable(w, u.at.tile(), home.tile(), rules.kind(u.kind).moves)
            && let Some(u) = w.units.get_mut(id)
        {
            u.orders.push(Order::Return);
        }
        return;
    }
    let most = if people == People::Rig { AT_CRYSTAL + 1 } else { AT_CRYSTAL };
    // Back to where it was, if there is room; else the best one at this base.
    let old = u.harvest.field.filter(|f| {
        w.fields.get(*f).is_some_and(|x| x.good == Good::Salt && x.left > 0 && x.middle().dist(home) <= HOME_LAND)
            && board.others(u, *f) < AT_CRYSTAL
    });
    if let Some(f) = old.or_else(|| board.next(w, id, Some(home), HOME_LAND, most)) {
        return go_to_field(w, board, id, f);
    }
    if people == People::Rig
        && let Some(r) = nearest_wreck(w, home, HOME_LAND)
        && let Some(u) = w.units.get_mut(id)
    {
        u.orders.push(Order::Scrap(r));
    }
}
/// The last free Siphon doesn't plant itself unasked: somebody must be able to build.
fn spare(w: &World, rules: &Rules, id: UnitId) -> bool {
    let Some(me) = w.units.get(id) else { return false };
    w.units.iter().any(|(o, u)| {
        o != id
            && u.kind == me.kind
            && u.player == me.player
            && u.gone.is_none()
            && !matches!(u.order(), Some(Order::Harvest(_) | Order::Build(..)))
            && rules.kind(u.kind).worker
    })
}
