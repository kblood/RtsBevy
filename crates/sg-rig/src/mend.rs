//! Mending: Torchers, Hoists and Mules bring machines and buildings back to full health for a little salt. Idle Torchers and Hoists do
//! it by themselves.

use sg_contract::*;

/// One stroke of work every half second.
const STROKE: u32 = HZ / 2;
/// A stroke mends so much, of a building twice as much.
fn skill(k: &Kind) -> i32 {
    match k.key {
        "torcher" => 6,
        "hoist" => 5,
        "mule" => 3,
        _ => 0,
    }
}
/// Percent of the price for all the health.
const PRICE: i32 = 25;
/// From edge to edge.
const REACH: i32 = ONE * 3 / 4;
/// An idle one looks so far round its post, follows so far, and stays out of it when an armed enemy is this near.
const LOOK: i32 = 5 * ONE;
const LEASH: i32 = 7 * ONE;
const DANGER: i32 = 4 * ONE;
/// Below this much salt nobody mends without being told.
const PURSE: i32 = 10;
/// Can't get there; tries again after a while.
const LOST: u32 = secs(3);
const AGAIN: u32 = secs(10);

/// Can this one mend that one (now or as soon as it is there)? For the right click.
pub fn can_mend(w: &World, rules: &Rules, mender: UnitId, target: UnitId) -> bool {
    let (Some(m), Some(t)) = (w.units.get(mender), w.units.get(target)) else { return false };
    let k = rules.kind(t.kind);
    mender != target
        && skill(rules.kind(m.kind)) > 0
        && m.here()
        && t.here()
        && t.finished()
        && t.image_until.is_none()
        && !w.enemies(m.player, t.player)
        && k.people == People::Rig
        && (k.machine || k.size.is_some())
        && t.hp < rules.most_hp(t)
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    let ids = w.units.iter().filter(|(_, u)| u.here() && u.image_until.is_none() && skill(rules.kind(u.kind)) > 0).map(|r| r.0);
    for id in ids.collect::<Vec<_>>() {
        let Some(u) = w.units.get(id) else { continue };
        match u.order().copied() {
            Some(Order::Mend(t)) => {
                let mine = u.rig.tending == Some(t);
                if mine && (now + id.0).is_multiple_of(STROKE) && !stays_with(w, rules, id, t) {
                    leave(w, id);
                } else {
                    mend(w, rules, out, id, t, mine);
                }
            }
            None if !rules.kind(u.kind).worker => {
                if (now + id.0).is_multiple_of(STROKE) {
                    look_round(w, rules, id);
                }
            }
            // On its way back.
            Some(Order::Move(p)) if u.rig.post == Some(p) => {}
            // Somebody has told it something else.
            _ => forget(w, id),
        }
    }
}
fn forget(w: &mut World, id: UnitId) {
    if let Some(u) = w.units.get_mut(id) {
        (u.rig.tending, u.rig.post) = (None, None);
    }
}
fn leave(w: &mut World, id: UnitId) {
    if let Some(u) = w.units.get_mut(id) {
        u.rig.tending = None;
        u.done();
    }
}

fn calm(w: &World, rules: &Rules, u: &Unit) -> bool {
    w.around(u.at, DANGER)
        .into_iter()
        .filter_map(|id| w.units.get(id))
        .all(|e| e.gone.is_some() || !w.enemies(u.player, e.player) || !w.sees(u.player, e) || rules.kind(e.kind).weapons.is_empty())
}
fn stays_with(w: &World, rules: &Rules, id: UnitId, t: UnitId) -> bool {
    let (Some(u), Some(t)) = (w.units.get(id), w.units.get(t)) else { return false };
    t.at.dist(u.rig.post.unwrap_or(u.at)) <= LEASH + t.radius && calm(w, rules, u)
}

fn look_round(w: &mut World, rules: &Rules, id: UnitId) {
    let Some(u) = w.units.get(id) else { return };
    let post = u.rig.post.unwrap_or(u.at);
    let ready = u.fight.target.is_none() && w.player(u.player).salt >= PURSE && !u.has(Affliction::Stunned, w.tick);
    let found = if ready && calm(w, rules, u) {
        let near = w
            .around(post, LOOK)
            .into_iter()
            .filter(|t| u.rig.skip.is_none_or(|s| s.0 != *t || s.1 <= w.tick) && can_mend(w, rules, id, *t));
        // The worst off first.
        near.filter_map(|t| w.units.get(t).map(|x| (x.hp * 100 / rules.most_hp(x).max(1), t))).min().map(|x| x.1)
    } else {
        None
    };
    let Some(u) = w.units.get_mut(id) else { return };
    if let Some(t) = found {
        (u.rig.tending, u.rig.post) = (Some(t), Some(post));
        u.orders.push(Order::Mend(t));
        return;
    }
    (u.rig.tending, u.rig.post) = (None, None);
    // Back to where it stood, but not out of a fight.
    if ready && u.at.dist(post) > ONE * 3 / 2 {
        u.rig.post = Some(post);
        u.orders.push(Order::Move(post));
    }
}

fn mend(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, t: UnitId, mine: bool) {
    let now = w.tick;
    let (Some(u), Some(x)) = (w.units.get(id), w.units.get(t)) else { return leave(w, id) };
    if !can_mend(w, rules, id, t) {
        return leave(w, id);
    }
    let k = rules.kind(x.kind);
    let (gap, to, player, stunned) = (w.gap(rules, u, x), x.at, u.player, u.has(Affliction::Stunned, now));
    let much = skill(rules.kind(u.kind)) * if k.size.is_some() { 2 } else { 1 };
    let much = much.min(rules.most_hp(x) - x.hp);
    let cost = much * k.salt * PRICE / rules.most_hp(x).max(1);
    let purse = w.player(player).salt;
    let Some(u) = w.units.get_mut(id) else { return };
    if gap > REACH {
        if u.walk.stuck > LOST {
            u.rig.skip = Some((t, now + AGAIN));
            out.extend((!mine).then_some(Event::Refused { player, why: Refusal::Reach }));
            return leave(w, id);
        }
        u.go = Go::Near(t, REACH / 2);
        return;
    }
    u.go = Go::Stay;
    if stunned {
        return;
    }
    if to != u.at {
        u.face = Pos { x: to.x - u.at.x, y: to.y - u.at.y };
        u.aim = u.face;
    }
    u.play(Clip::Work, now);
    if !(now + id.0).is_multiple_of(STROKE) {
        return;
    }
    let debt = u.rig.debt + cost;
    if debt / 100 > purse {
        out.push(Event::Refused { player, why: Refusal::Salt });
        return leave(w, id);
    }
    u.rig.debt = debt % 100;
    w.player_mut(player).pay(debt / 100, 0);
    w.asks.heal.push((t, much));
}
