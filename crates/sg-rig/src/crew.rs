//! Hook of the Hoist, Overtime and Flare of the Bosun, the legs of the Piledriver, and the energy for them.

use crate::ground::{in_map, spot};
use sg_contract::*;

/// Legs down or up.
const SET: u32 = secs(2);
/// The hook flies, then the catch slides at ten tiles a second and lies stunned for a moment.
const THROW: u32 = 6;
const SLIDE: i32 = speed(1000);
const DIZZY: u32 = HZ * 3 / 4;
/// Between Hoist and catch.
const BESIDE: i32 = ONE / 4;
/// Bosun: how long, and how far round her.
const OVERTIME: u32 = secs(10);
const CALLS: i32 = 3 * ONE;
const FLARE: u32 = secs(12);
const LIT: i32 = 5 * ONE;
/// Tenths of energy that come back a second.
const ENERGY: i32 = 7;
/// Without a row in the rules: energy, pause, reach.
const USUAL: (i32, u32, i32) = (50, HZ, 7 * ONE);
/// The arm is up for so long after a call.
const GESTURE: u32 = 12;
const LOST: u32 = secs(3);

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    for (_, u) in w.units.iter_mut().filter(|(_, u)| u.gone.is_none()) {
        let k = rules.kind(u.kind);
        // Seven tenths a second in even steps: `energy` never jumps.
        if k.people == People::Rig && k.energy > 0 && now * ENERGY as u32 % HZ < ENERGY as u32 {
            u.energy = (u.energy + 1).min(k.energy * 10);
        }
        if u.rig.hook.is_some_and(|h| h.1 <= now) {
            u.rig.hook = None;
        }
    }
    let mine = w.units.iter().filter(|(_, u)| u.here() && rules.kind(u.kind).people == People::Rig);
    let busy = mine.filter(|(_, u)| u.rig.setting.is_some() || !u.orders.is_empty()).map(|r| r.0);
    for id in busy.collect::<Vec<_>>() {
        legs(w, rules, out, id);
        let Some(Order::Cast(a, target)) = w.units.get(id).and_then(|u| u.order().copied()) else { continue };
        match a {
            Ability::Hook | Ability::Overtime | Ability::Flare => cast(w, rules, out, id, a, target),
            // `legs` and `wagon` finish these themselves; whoever has neither forgets it.
            Ability::Set | Ability::Pack if can(w, rules, id, a) => {}
            _ => finish(w, id, None, out),
        }
    }
    flares(w);
}
fn finish(w: &mut World, id: UnitId, why: Option<Refusal>, out: &mut Vec<Event>) {
    if let Some(u) = w.units.get_mut(id) {
        u.done();
        out.extend(why.map(|why| Event::Refused { player: u.player, why }));
    }
}
fn can(w: &World, rules: &Rules, id: UnitId, a: Ability) -> bool {
    w.units.get(id).is_some_and(|u| {
        let k = rules.kind(u.kind);
        k.abilities.contains(&a) || (a == Ability::Pack && crate::packs(k))
    })
}

/// Set: 2 s, then `Unit::set` turns over. Sent away with its legs down, it takes them up first.
fn legs(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId) {
    let now = w.tick;
    if !can(w, rules, id, Ability::Set) {
        return;
    }
    let Some(u) = w.units.get(id) else { return };
    let away = match u.order() {
        Some(Order::Move(_) | Order::AttackMove(_) | Order::Patrol(..) | Order::Follow(_) | Order::Board(_)) => true,
        Some(Order::Attack(t)) => w.units.get(*t).is_some_and(|t| {
            let most = rules.kind(u.kind).weapons.iter().map(|g| rules.reach_of(u, w.player(u.player), g)).max();
            w.gap(rules, u, t) > most.unwrap_or(0) + ONE
        }),
        _ => false,
    };
    let Some(u) = w.units.get_mut(id) else { return };
    let told = matches!(u.order(), Some(Order::Cast(Ability::Set, _)));
    match u.rig.setting {
        Some(until) if until <= now => {
            u.rig.setting = None;
            u.set = !u.set;
            if told {
                u.done();
            }
        }
        Some(_) => u.go = Go::Stay,
        None if told || (u.set && away) => {
            u.rig.setting = Some(now + SET);
            u.busy_until = now + SET;
            u.go = Go::Stay;
            u.play_again(Clip::Special, now);
            out.push(Event::Set { unit: id, on: !u.set });
        }
        None => {}
    }
}

fn cast(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, a: Ability, target: Target) {
    let now = w.tick;
    let (energy, rest, reach) = rules.ability(a).map_or(USUAL, |r| (r.energy, r.rest, r.reach));
    let Some(u) = w.units.get(id) else { return };
    if u.has(Affliction::Stunned, now) || u.rig.rest_until > now || u.busy_until > now {
        return;
    }
    if !can(w, rules, id, a) || u.image_until.is_some() {
        return finish(w, id, None, out);
    }
    if u.energy < energy * 10 {
        return finish(w, id, Some(Refusal::Energy), out);
    }
    let (at, player, stuck) = (u.at, u.player, u.walk.stuck);
    let to = match (a, target) {
        (Ability::Overtime, _) => {
            overtime(w, rules, player, at, if reach > 0 { reach } else { CALLS });
            at
        }
        (Ability::Flare, Target::Place(p)) if in_map(&w.map, p) => {
            if at.dist(p) > reach {
                return nearer(w, id, stuck, Go::To(p, reach - ONE / 4), out);
            }
            let zone = Zone { kind: ZoneKind::Flare, player, at: p, radius: LIT, from: now, until: now + FLARE, of: None };
            w.zones.add(zone);
            p
        }
        (Ability::Hook, Target::Unit(t)) => {
            let Some(x) = w.units.get(t).filter(|x| x.here() && w.enemies(player, x.player) && w.sees(player, x)) else {
                return finish(w, id, Some(Refusal::Target), out);
            };
            if !hookable(rules, x) {
                return finish(w, id, Some(Refusal::Target), out);
            }
            if w.units.get(id).is_some_and(|u| w.gap(rules, u, x) > reach) {
                return nearer(w, id, stuck, Go::Near(t, reach - ONE / 2), out);
            }
            let to = x.at;
            hook(w, rules, id, t);
            to
        }
        _ => return finish(w, id, Some(Refusal::Target), out),
    };
    let Some(u) = w.units.get_mut(id) else { return };
    u.done();
    u.energy -= energy * 10;
    u.rig.rest_until = now + rest;
    u.busy_until = u.rig.hook.map_or(now + GESTURE, |h| h.1);
    if to != at {
        u.face = Pos { x: to.x - at.x, y: to.y - at.y };
        u.aim = u.face;
    }
    u.play_again(Clip::Special, now);
    out.push(Event::Cast { ability: a, unit: id, player, at, to });
}
fn nearer(w: &mut World, id: UnitId, stuck: u32, go: Go, out: &mut Vec<Event>) {
    if stuck > LOST {
        return finish(w, id, Some(Refusal::Reach), out);
    }
    if let Some(u) = w.units.get_mut(id) {
        u.go = go;
    }
}

/// Not the largest, nothing that is built, nobody who has dug in, and nobody twice at a time.
fn hookable(rules: &Rules, x: &Unit) -> bool {
    let k = rules.kind(x.kind);
    k.size.is_none() && k.body != Body::Huge && !x.set && x.rig.drag.is_none()
}
fn hook(w: &mut World, rules: &Rules, id: UnitId, t: UnitId) {
    let now = w.tick;
    let (Some(u), Some(x)) = (w.units.get(id), w.units.get(t)) else { return };
    let (apart, by, k) = (u.radius + x.radius + BESIDE, u.player, rules.kind(x.kind));
    // In front of the Hoist, or beside it when there is a wall or water.
    let mut to = u.at.toward(x.at, apart);
    if !w.map.open_to(to.tile(), k.moves) || !in_map(&w.map, to) {
        to = spot(&w.map, u.at, 0, apart, k.moves).unwrap_or(u.at);
    }
    let until = now + THROW + (x.at.dist(to) / SLIDE) as u32 + 4;
    w.asks.ail.push((t, Ailment { what: Affliction::Stunned, until: until + DIZZY, by }));
    if let Some(x) = w.units.get_mut(t) {
        x.rig.drag = Some(Drag { to, from: now + THROW, until });
    }
    if let Some(u) = w.units.get_mut(id) {
        u.rig.hook = Some((t, until));
    }
}
fn overtime(w: &mut World, rules: &Rules, by: PlayerId, at: Pos, reach: i32) {
    let until = w.tick + OVERTIME;
    for f in w.around(at, reach) {
        let Some(x) = w.units.get(f) else { continue };
        if x.here() && !w.enemies(by, x.player) && rules.kind(x.kind).size.is_none() {
            w.asks.ail.push((f, Ailment { what: Affliction::Overtime, until, by }));
        }
    }
}
/// Shown by the light: hidden ones, too. `sight` uncovers the ground of the zone.
fn flares(w: &mut World) {
    let now = w.tick;
    if w.zones.iter().all(|(_, z)| z.kind != ZoneKind::Flare) {
        return;
    }
    w.zones.retain(|_, z| z.kind != ZoneKind::Flare || z.until > now);
    if !now.is_multiple_of(HZ / 4) {
        return;
    }
    let lit: Vec<(Pos, i32, PlayerId)> =
        w.zones.iter().filter(|(_, z)| z.kind == ZoneKind::Flare).map(|(_, z)| (z.at, z.radius, z.player)).collect();
    for (at, radius, by) in lit {
        for e in w.around(at, radius) {
            if w.units.get(e).is_some_and(|e| w.enemies(by, e.player) && e.hidden) {
                w.asks.ail.push((e, Ailment { what: Affliction::Revealed, until: now + HZ, by }));
            }
        }
    }
}

/// After all others have said where they go: who hangs on a hook goes there, who stands on its legs or holds a rope stays.
pub fn after_fight(w: &mut World, rules: &Rules) {
    let now = w.tick;
    for (_, u) in w.units.iter_mut() {
        if let Some(d) = u.rig.drag {
            if u.gone.is_some() || u.inside.is_some() || u.at == d.to || now >= d.until {
                u.rig.drag = None;
                u.go = Go::Stay;
            } else {
                u.go = if now >= d.from { Go::Flung(d.to, SLIDE) } else { Go::Stay };
            }
        } else if rules.kind(u.kind).people == People::Rig && (u.set || u.rig.setting.is_some() || u.rig.hook.is_some()) {
            u.go = Go::Stay;
        }
    }
}
