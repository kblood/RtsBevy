//! A Hoist that is sent to a wreck takes it on the rope, brings it to the nearest Yard, and drives back for more. Mules take it apart there,
//! or a crew starts it in peace.

use sg_contract::*;

/// Sent this near to a wreck (from its edge) means: that one.
const MEANT: i32 = ONE;
/// Length of the rope.
const ROPE: i32 = ONE / 2;
/// Not worth it any nearer to the Yard than this; it is let down so far from its wall.
const HOME: i32 = 8 * ONE;
const YARD: i32 = 5 * ONE / 2;

pub fn step(w: &mut World, rules: &Rules) {
    let hoists = w.units.iter().filter(|(_, u)| u.gone.is_none() && rules.kind(u.kind).abilities.contains(&Ability::Hook));
    for id in hoists.map(|r| r.0).collect::<Vec<_>>() {
        let Some(u) = w.units.get(id) else { continue };
        if let Some(x) = u.rig.tows {
            pull(w, rules, id, x);
        }
        match w.units.get(id).and_then(|u| u.order().copied()) {
            Some(Order::Move(p)) => {
                if let Some(u) = w.units.get_mut(id) {
                    // The way back from mending is nobody's order.
                    u.rig.sent = Some(p).filter(|_| u.rig.post.is_none());
                }
            }
            None => arrived(w, rules, id),
            _ => {
                if let Some(u) = w.units.get_mut(id) {
                    u.rig.sent = None;
                }
            }
        }
    }
}

/// The wreck comes along wherever the Hoist drives, and doesn't rust away on the rope.
fn pull(w: &mut World, rules: &Rules, id: UnitId, wreck: WreckId) {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return };
    let (at, radius, here) = (u.at, u.radius, u.here() && u.rig.drag.is_none());
    match w.wrecks.get_mut(wreck) {
        // Nobody pulls it away under the hands of a crew.
        Some(x) if here && x.by.is_none() => {
            let long = radius + rules.kind(x.kind).radius + ROPE;
            let far = x.at.dist(at);
            if far > long {
                x.face = Pos { x: at.x - x.at.x, y: at.y - x.at.y };
                x.at = x.at.toward(at, far - long);
            }
            x.since = now;
        }
        _ => u.rig.tows = None,
    }
}

/// No orders left. Was it sent to a wreck? Then home with that. Has it brought one home? Then let go.
fn arrived(w: &mut World, rules: &Rules, id: UnitId) {
    let Some(u) = w.units.get_mut(id) else { return };
    let Some(place) = u.rig.sent.take() else { return };
    if u.rig.tows.take().is_some() {
        // Brought home and not sent anywhere else on the way: back for more.
        if let Some((home, back)) = u.rig.tour.take()
            && home == place
        {
            u.orders.push(Order::Move(back));
        }
        return;
    }
    let (at, player, radius) = (u.at, u.player, u.radius);
    let towed: Vec<WreckId> = w.units.iter().filter_map(|(_, u)| u.rig.tows).collect();
    let near = w.wrecks.iter().filter(|(id, x)| x.hp > 0 && x.by.is_none() && !towed.contains(id));
    let near = near.map(|(id, x)| (x.at.dist(place) - rules.kind(x.kind).radius, id)).filter(|x| x.0 <= MEANT).min();
    let Some((_, wreck)) = near else { return };
    if w.wrecks.get(wreck).is_none_or(|x| x.at.dist(at) > radius + rules.kind(x.kind).radius + 2 * ONE) {
        return;
    }
    let yards =
        w.units.iter().filter(|(_, y)| y.player == player && y.gone.is_none() && y.finished() && !y.rig.packed && rules.kind(y.kind).main);
    let Some((far, yard, wall)) = yards.map(|(_, y)| (y.at.dist(at), y.at, y.radius)).min_by_key(|y| y.0) else { return };
    if far < HOME {
        return;
    }
    let Some(u) = w.units.get_mut(id) else { return };
    u.rig.tows = Some(wreck);
    let home = yard.toward(at, wall + YARD);
    u.rig.tour = Some((home, at));
    u.orders.push(Order::Move(home));
}
