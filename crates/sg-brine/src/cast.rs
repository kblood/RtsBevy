//! Abilities by order: Ink, Grab, Puff, Swallow and the call of the Moon Altar. (`Set` is in `set.rs`.)

use crate::{
    beasts::{free, way},
    life::KILL,
    tide,
};
use sg_contract::*;

/// While it does it.
const CAST: u32 = 14;
const INK_WIDE: i32 = 3 * ONE;
const INK_LASTS: u32 = secs(10);
pub const POISON_WIDE: i32 = 2 * ONE;
const POISON_LASTS: u32 = secs(8);
const GRAB_LASTS: u32 = secs(5);
/// It lets go when it has lost so many percent of its health since, or the one it holds is dragged away so far.
const GRAB_PAIN: i32 = 25;
const GRAB_SLIPS: i32 = 2 * ONE;
const DIGESTS: u32 = secs(15);
/// Percent of the health of the meal that the Leviathan gets.
const FEEDS: i32 = 50;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    // Grips and bellies first: they can end by any order, or by none.
    let busy: Vec<UnitId> = w.units.iter().filter(|(_, u)| u.brine.grab.is_some() || u.brine.swallowed.is_some()).map(|r| r.0).collect();
    for id in busy {
        hold(w, rules, id);
        digest(w, rules, id, out);
    }
    let casts: Vec<(UnitId, Ability, Target)> = w
        .units
        .iter()
        .filter_map(|(id, u)| match u.order() {
            Some(Order::Cast(a, t)) if ours(*a) && u.brine.grab.is_none() && free(u, w.tick) && u.finished() => Some((id, *a, *t)),
            _ => None,
        })
        .collect();
    for (id, a, target) in casts {
        match cast(w, rules, id, a, target, out) {
            Ok(Done::Yes) => done(w, id),
            Ok(Done::OnTheWay) => {}
            Err(why) => {
                if let Some(u) = w.units.get(id) {
                    out.push(Event::Refused { player: u.player, why });
                }
                done(w, id);
            }
        }
    }
}
/// The Leviathan has fallen: out comes who was in it, alive.
pub fn fallen(w: &mut World) {
    let bellies: Vec<(UnitId, Pos)> =
        w.units.iter().filter(|(_, u)| u.gone.is_some()).filter_map(|(_, u)| u.brine.swallowed.map(|s| (s.0, u.at))).collect();
    for (id, at) in bellies {
        if let Some(v) = w.units.get_mut(id) {
            v.inside = None;
            (v.at, v.was) = (at, at);
            v.play_again(Clip::Spawn, w.tick);
        }
    }
}

fn ours(a: Ability) -> bool {
    matches!(a, Ability::Ink | Ability::Grab | Ability::Puff | Ability::Swallow | Ability::CallTide)
}
fn done(w: &mut World, id: UnitId) {
    if let Some(u) = w.units.get_mut(id) {
        u.done();
    }
}
enum Done {
    Yes,
    OnTheWay,
}

/// Can `u` do this now, whatever it aims at? For grey buttons, too.
pub fn may_cast(w: &World, rules: &Rules, id: UnitId, a: Ability) -> Result<(), Refusal> {
    let u = w.units.get(id).ok_or(Refusal::Target)?;
    if !rules.kind(u.kind).abilities.contains(&a) || !u.finished() || (a == Ability::Swallow && u.brine.swallowed.is_some()) {
        return Err(Refusal::Target);
    }
    let energy = rules.ability(a).map_or(0, |r| r.energy) * 10;
    if u.energy < energy || u.brine.rests(a, w.tick) > 0 { Err(Refusal::Energy) } else { Ok(()) }
}
/// Can this one be held, or swallowed whole? Not the largest, no buildings, nobody in the air.
fn fits(w: &World, rules: &Rules, by: PlayerId, v: &Unit) -> bool {
    let k = rules.kind(v.kind);
    v.here() && w.enemies(by, v.player) && w.sees(by, v) && k.size.is_none() && !k.flies && k.body != Body::Huge
}

fn cast(w: &mut World, rules: &Rules, id: UnitId, a: Ability, target: Target, out: &mut Vec<Event>) -> Result<Done, Refusal> {
    may_cast(w, rules, id, a)?;
    let now = w.tick;
    let (reach, energy, rest) = rules.ability(a).map_or((ONE, 0, 0), |r| (r.reach, r.energy, r.rest));
    let u = w.units.get(id).ok_or(Refusal::Target)?;
    let (player, from) = (u.player, u.at);
    // Near enough? Otherwise there first.
    let (go, to) = match (a, target) {
        (Ability::Ink, Target::Place(p)) => ((from.dist(p) > reach).then_some(Go::To(p, reach)), p),
        (Ability::Grab | Ability::Swallow, Target::Unit(t)) => {
            let v = w.units.get(t).filter(|v| fits(w, rules, player, v)).ok_or(Refusal::Target)?;
            let reach = reach.max(ONE / 4);
            ((w.gap(rules, u, v) > reach).then_some(Go::Near(t, reach * 3 / 4)), v.at)
        }
        (Ability::Puff | Ability::CallTide, _) => (None, from),
        _ => return Err(Refusal::Target),
    };
    if let Some(go) = go {
        if u.has(Affliction::Held, now) || u.walk.stuck > secs(3) {
            return Err(Refusal::Reach);
        }
        if let Some(u) = w.units.get_mut(id) {
            u.go = go;
        }
        return Ok(Done::OnTheWay);
    }
    if a == Ability::CallTide && !tide::call(w, rules, player, out) {
        return Err(Refusal::Target);
    }
    let Some(u) = w.units.get_mut(id) else { return Ok(Done::Yes) };
    u.energy -= energy * 10;
    u.brine.resting.retain(|r| r.0 != a && r.1 > now);
    u.brine.resting.push((a, now + rest));
    u.go = Go::Stay;
    u.play_again(if a == Ability::Grab { Clip::AttackB } else { Clip::Special }, now);
    if to != from {
        u.face = way(from, to);
        u.aim = u.face;
    }
    if rules.kind(u.kind).size.is_none() {
        u.busy_until = now + CAST;
    }
    out.push(Event::Cast { ability: a, unit: id, player, at: from, to });
    match (a, target) {
        (Ability::Ink, _) => cloud(w, ZoneKind::Ink, player, to, INK_WIDE, INK_LASTS),
        (Ability::Puff, _) => cloud(w, ZoneKind::Poison, player, from, POISON_WIDE, POISON_LASTS),
        (Ability::Grab, Target::Unit(t)) => {
            u.brine.grab = Some((t, now + GRAB_LASTS));
            u.brine.grab_hp = u.hp;
            hold(w, rules, id);
            // The order stays until the grip opens.
            return Ok(Done::OnTheWay);
        }
        (Ability::Swallow, Target::Unit(t)) => {
            u.brine.swallowed = Some((t, now + DIGESTS));
            if let Some(v) = w.units.get_mut(t) {
                v.inside = Some(id);
                v.orders.clear();
                v.go = Go::Stay;
                v.harvest.working = false;
                v.brine.grab = None;
            }
        }
        _ => {}
    }
    Ok(Done::Yes)
}
pub fn cloud(w: &mut World, kind: ZoneKind, player: PlayerId, at: Pos, radius: i32, lasts: u32) {
    let from = w.tick;
    w.zones.add(Zone { kind, player, at, radius, from, until: from + lasts, of: None });
}

/// Eight arms round one enemy. Whoever wants it back hits the Inkweaver.
fn hold(w: &mut World, rules: &Rules, id: UnitId) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let Some((whom, until)) = u.brine.grab else { return };
    let holds = u.here()
        && now < until
        && matches!(u.order(), Some(Order::Cast(Ability::Grab, _)))
        && !u.has(Affliction::Stunned, now)
        && u.hp >= u.brine.grab_hp - rules.most_hp(u) * GRAB_PAIN / 100
        && w.units
            .get(whom)
            .is_some_and(|v| v.here() && w.gap(rules, u, v) <= rules.ability(Ability::Grab).map_or(ONE, |r| r.reach) + GRAB_SLIPS);
    let by = u.player;
    let Some(u) = w.units.get_mut(id) else { return };
    if !holds {
        u.brine.grab = None;
        u.busy_until = now;
        // Another order has already taken its place, or it is done with this one.
        if matches!(u.order(), Some(Order::Cast(Ability::Grab, _))) {
            u.done();
        }
        return;
    }
    u.busy_until = now + 2;
    u.go = Go::Stay;
    u.play(Clip::AttackB, now);
    if now.is_multiple_of(4) || until == now + GRAB_LASTS {
        for what in [Affliction::Held, Affliction::Stunned] {
            w.asks.ail.push((whom, Ailment { what, until: now + 7, by }));
        }
    }
}

fn digest(w: &mut World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let Some((whom, when)) = u.brine.swallowed else { return };
    let (by, at) = (u.player, u.at);
    let Some(v) = w.units.get(whom).filter(|v| v.gone.is_none()) else {
        if let Some(u) = w.units.get_mut(id) {
            u.brine.swallowed = None;
        }
        return;
    };
    if now < when {
        return;
    }
    let much = rules.most_hp(v) * FEEDS / 100;
    // A Boxcar goes down with everybody in it.
    let mut meal = v.cargo.clone();
    meal.push(whom);
    for one in meal {
        let Some(v) = w.units.get_mut(one) else { continue };
        // Nothing is left of it: neither wreck nor shards.
        v.gone = Some(Gone::Used);
        v.hp = 0;
        (v.at, v.was) = (at, at);
        out.push(Event::Fell { unit: one, kind: v.kind, player: v.player, by, at, face: v.face, age: v.age });
    }
    if let Some(u) = w.units.get_mut(id) {
        u.brine.swallowed = None;
        // A meal is a kill, too.
        u.brine.deeds += KILL;
        u.brine.grown += KILL;
    }
    w.asks.heal.push((id, much));
}
