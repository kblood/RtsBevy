//! What falls leaves a wreck, its crew climbs out, and any crew member can start it again.

use crate::{
    ground::{beside, calm, spot},
    wagon,
};
use sg_contract::*;

/// Ticks a wreck lies there (from `Wreck::since`).
pub const LIES: u32 = secs(60);
/// So much of the price is left in it, in percent; and one part in so many of the health.
const SALT_LEFT: i32 = 40;
const HP_PART: i32 = 3;
/// Ticks of work until it runs (`Wreck::started`, for a bar); a second pair of hands makes it half as quick again.
pub const START: u32 = secs(6);
/// Health in percent: of a machine that was started again, and of those who climbed out.
const STARTS_WITH: i32 = 40;
const CREW_WITH: i32 = 50;
/// A wreck somebody has eaten into starts weaker, but not below this.
const PICKED_OVER: i32 = 15;
/// Nobody's army is larger than this, not even with wrecks. (Bunks are not asked for: whoever saves a machine may keep it.)
const MOST_ROOM: i32 = 200;
/// Crew that finds its wreck taken looks so far for another one.
const NEXT: i32 = 5 * ONE;
/// Who climbed out and was left alone for so long gets in again, if no enemy is this near and the wreck is not far.
const AFTER: u32 = secs(4);
const QUIET: i32 = 9 * ONE;
const OWN: i32 = 4 * ONE;
/// Gives up when it can't get there for so long.
const LOST: u32 = secs(4);

/// The nearest wreck within `reach` (parts, from middle to middle) which this unit could be sent to. For the button and the right click.
pub fn wreck_near(w: &World, unit: UnitId, reach: i32) -> Option<WreckId> {
    let at = w.units.get(unit).filter(|u| u.here())?.at;
    nearest(w, at, reach, &[])
}
fn nearest(w: &World, at: Pos, reach: i32, but: &[WreckId]) -> Option<WreckId> {
    let far = i64::from(reach) * i64::from(reach);
    let free = w.wrecks.iter().filter(|(id, x)| x.hp > 0 && x.salt > 0 && !but.contains(id));
    free.map(|(id, x)| (x.at.dist2(at), id)).filter(|x| x.0 <= far).min().map(|x| x.1)
}

/// Can this one start that wreck?
pub fn may_man(w: &World, rules: &Rules, unit: UnitId, wreck: WreckId) -> Result<(), Refusal> {
    let Some(u) = w.units.get(unit).filter(|u| u.gone.is_none()) else { return Err(Refusal::Target) };
    let Some(x) = w.wrecks.get(wreck) else { return Err(Refusal::Target) };
    let k = rules.kind(u.kind);
    if !k.crew || u.image_until.is_some() {
        return Err(Refusal::Target);
    }
    let room = rules.kind(x.kind).room;
    if room > 0 && w.player(u.player).room_used - k.room + room > MOST_ROOM {
        return Err(Refusal::Room);
    }
    Ok(())
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    back_in(w, rules);
    let ids = w.units.iter().filter(|(_, u)| matches!(u.order(), Some(Order::Man(_))) && u.here()).map(|r| r.0);
    let mut taken: Vec<(PlayerId, WreckId)> = Vec::new();
    let mut at_work: Vec<(WreckId, UnitId)> = Vec::new();
    for id in ids.collect::<Vec<_>>() {
        if let Some(wreck) = man(w, rules, out, id, &mut taken) {
            at_work.push((wreck, id));
        }
    }
    for wid in w.wrecks.ids() {
        let mut hands = at_work.iter().filter(|x| x.0 == wid).map(|x| x.1);
        let (first, second) = (hands.next(), hands.next());
        let Some(x) = w.wrecks.get_mut(wid) else { continue };
        x.by = first;
        match first {
            None => x.started = x.started.saturating_sub(1),
            Some(_) => x.started += 1 + u32::from(second.is_some() && now.is_multiple_of(2)),
        }
        if x.started >= START
            && let Some(id) = first
        {
            start_again(w, rules, out, wid, id);
        }
    }
    // One that is being started doesn't rust away under the hands of the crew.
    w.wrecks.retain(|_, x| x.hp > 0 && x.salt > 0 && (x.by.is_some() || now < x.since + LIES));
}

/// Idle crew that climbed out of a machine goes back to it by itself as soon as it is quiet. Whoever was sent somewhere stays there.
fn back_in(w: &mut World, rules: &Rules) {
    let now = w.tick;
    let due: Vec<WreckId> = w
        .wrecks
        .iter()
        .filter(|(id, x)| {
            x.by.is_none() && now >= x.since + AFTER && (now + id.0).is_multiple_of(HZ / 2) && rules.kind(x.kind).size.is_none()
        })
        .map(|r| r.0)
        .collect();
    for wreck in due {
        let Some(x) = w.wrecks.get(wreck) else { continue };
        let near: Vec<(UnitId, &Unit)> = w.around(x.at, OWN).into_iter().filter_map(|id| w.units.get(id).map(|u| (id, u))).collect();
        if near.iter().any(|(_, u)| u.order() == Some(&Order::Man(wreck))) {
            continue;
        }
        // Born in the tick in which it fell: its own crew.
        let own = near.into_iter().find(|(id, u)| {
            u.born == x.since
                && u.player == x.player
                && u.orders.is_empty()
                && u.fight.target.is_none()
                && may_man(w, rules, *id, wreck).is_ok()
                && calm(w, rules, u, QUIET)
        });
        if let Some(u) = own.map(|o| o.0).and_then(|id| w.units.get_mut(id)) {
            u.orders.push(Order::Man(wreck));
        }
    }
}

/// Goes there. The wreck, once it has its hands on it.
fn man(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, taken: &mut Vec<(PlayerId, WreckId)>) -> Option<WreckId> {
    let now = w.tick;
    let u = w.units.get(id)?;
    let Some(Order::Man(mut wid)) = u.order().copied() else { return None };
    let (player, at) = (u.player, u.at);
    // A whole troop sent to one wreck shares out all that lie there.
    let gone = w.wrecks.get(wid).is_none();
    let mine: Vec<WreckId> = taken.iter().filter(|t| t.0 == player).map(|t| t.1).collect();
    if gone || mine.contains(&wid) {
        let round = w.wrecks.get(wid).map_or(at, |x| x.at);
        match nearest(w, round, NEXT, &mine) {
            Some(other) if rules.kind(u.kind).crew => wid = other,
            _ if gone => {
                w.units.get_mut(id)?.done();
                return None;
            }
            _ => {}
        }
    }
    let refused = may_man(w, rules, id, wid).err();
    let x = w.wrecks.get(wid)?;
    let (to, near) = (x.at, rules.kind(x.kind).radius);
    let u = w.units.get_mut(id)?;
    let why = refused.or((u.walk.stuck > LOST).then_some(Refusal::Reach));
    if let Some(why) = why {
        u.done();
        out.push(Event::Refused { player, why });
        return None;
    }
    if let Some(first) = u.orders.first_mut() {
        *first = Order::Man(wid);
    }
    taken.push((player, wid));
    if u.has(Affliction::Stunned, now) {
        return None;
    }
    let near = near + u.radius;
    if u.at.dist(to) > near + ONE * 3 / 4 {
        u.go = Go::To(to, near + ONE / 4);
        return None;
    }
    u.go = Go::Stay;
    if to != u.at {
        u.face = Pos { x: to.x - u.at.x, y: to.y - u.at.y };
        u.aim = u.face;
    }
    u.play(Clip::Work, now);
    Some(wid)
}

fn start_again(w: &mut World, rules: &Rules, out: &mut Vec<Event>, wid: WreckId, id: UnitId) {
    let Some(x) = w.wrecks.get_mut(wid) else { return };
    let k = rules.kind(x.kind);
    let full = salt_in(k).max(1);
    let hp = (STARTS_WITH * x.salt / full).clamp(PICKED_OVER, STARTS_WITH);
    let (kind, at, face) = (x.kind, x.at, x.face);
    // Out of the table at the end of `step`.
    x.hp = 0;
    let Some(u) = w.units.get_mut(id) else { return };
    let player = u.player;
    // What the crew member had to do next, the machine does.
    let orders: Vec<Order> = u.orders.iter().skip(1).copied().filter(|o| goes_on(o, k)).collect();
    u.done();
    u.gone = Some(Gone::Used);
    let new = NewUnit { face, hp, orders, ..NewUnit::of(kind, player, at) };
    if k.size.is_some() {
        wagon::put_packed(w, rules, new);
    } else {
        w.ask_unit(new);
    }
    out.push(Event::Restarted { at, player, kind });
}
fn goes_on(o: &Order, k: &Kind) -> bool {
    match o {
        Order::Move(_) | Order::Follow(_) => true,
        Order::AttackMove(_) | Order::Attack(_) | Order::AttackGround(_) | Order::Patrol(..) | Order::Hold => k.size.is_none(),
        _ => false,
    }
}
fn salt_in(k: &Kind) -> i32 {
    (k.salt * SALT_LEFT / 100).max(1)
}

pub fn fallen(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    workers_out(w, rules);
    let machines = w.units.iter().filter(|(_, u)| matches!(u.gone, Some(Gone::Killed(_))) && rules.kind(u.kind).people == People::Rig);
    for id in machines.map(|r| r.0).collect::<Vec<_>>() {
        fall(w, rules, out, id);
    }
}
/// Whoever was at work in a pump that is gone, however it went, stands beside it.
fn workers_out(w: &mut World, rules: &Rules) {
    let lost = |u: &Unit| {
        let host = w.units.get(u.inside.filter(|_| u.gone.is_none() && rules.kind(u.kind).worker)?)?;
        let pump = host.gone.is_some() && rules.kind(host.kind).people == People::Rig && rules.kind(host.kind).size.is_some();
        pump.then_some((host.at, host.radius + u.radius))
    };
    let all: Vec<_> = w.units.iter().filter_map(|(id, u)| Some((id, lost(u)?))).collect();
    for (i, (id, (at, far))) in all.into_iter().enumerate() {
        let p = spot(&w.map, at, i, far, Moves::Foot).unwrap_or(at);
        if let Some(u) = w.units.get_mut(id) {
            (u.inside, u.at, u.was, u.go) = (None, p, p, Go::Stay);
        }
    }
}
fn fall(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId) {
    let Some(u) = w.units.get(id) else { return };
    let k = rules.kind(u.kind);
    // Images leave nothing, a site was not worth anything yet, and what a Leviathan has eaten stays eaten.
    if u.image_until.is_some() || !u.finished() || u.inside.is_some() {
        return;
    }
    let (kind, player, at, face) = (u.kind, u.player, u.at, u.face);
    // A wreck in deep water or on a rock is lost; the crew swims or jumps if land is near.
    let solid = w.map.get(at.tile()).is_some_and(|c| !matches!(c.ground, Ground::Deep | Ground::Rock));
    if (k.machine || k.size.is_some()) && solid {
        let row = Wreck { kind, player, at, face, hp: (k.hp / HP_PART).max(1), salt: salt_in(k), since: w.tick, started: 0, by: None };
        let wreck = w.wrecks.add(row);
        out.push(Event::Wrecked { wreck, at });
    }
    let Some(rivet) = rules.ids().find(|r| rules.kind(*r).key == "rivet") else { return };
    let small = rules.kind(rivet).radius;
    let way = w.dice(Stream::Rig, id.0).below(8) as usize;
    // The tiles under a building are free only at the end of the tick.
    let edge = if k.size.is_some() { k.radius + small } else { (k.radius / 2).max(small) };
    let mut crew = 0;
    for i in 0..usize::from(k.crewed_by) {
        // Opposite sides first: 0 4 2 6, then those between.
        let turn = way + [0, 4, 2, 6, 1, 5, 3, 7][i % 8];
        let Some(p) = spot(&w.map, at, turn, edge, Moves::Foot) else { continue };
        let out_there = beside(Pos::default(), turn, ONE);
        w.ask_unit(NewUnit { hp: CREW_WITH, face: out_there, ..NewUnit::of(rivet, player, p) });
        crew += 1;
    }
    if crew > 0 {
        out.push(Event::Bailed { at, player, crew });
    }
}
