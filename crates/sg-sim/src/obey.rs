//! Puts `What::Order` and `What::Stop` into `Unit::orders`: whose unit is it, who of the group does it, can it, where does each stand.
//! What an order means for one unit is in `sense.rs`, the places of a group in `rows.rs`. Owner: lane `match`.

use crate::{rows, sense};
use sg_contract::*;

/// More orders than this nobody waits for.
const MOST_ORDERS: usize = 32;
/// Crew sent to one wreck also starts those this near to it.
const NEIGHBOURS: i32 = 6 * ONE;

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    if w.now.iter().all(|c| !matches!(c.what, What::Order { .. } | What::Stop)) {
        return;
    }
    let now = std::mem::take(&mut w.now);
    for c in &now {
        if w.players.get(usize::from(c.by.0)).is_none_or(|p| p.lost) {
            continue;
        }
        match c.what {
            What::Order { order, queue } => give(w, rules, c, order, queue, out),
            What::Stop => {
                for id in fit(w, rules, c) {
                    if let Some(u) = w.units.get_mut(id) {
                        u.orders.clear();
                        u.go = Go::Stay;
                    }
                }
            }
            _ => {}
        }
    }
    w.now = now;
}

/// Those of the command that can take orders at all: finished, not cargo, and no Reef, which harvests for life. A worker in a pump may be
/// called out.
fn fit(w: &World, rules: &Rules, c: &Command) -> Vec<UnitId> {
    let mut ids = w.own(c);
    ids.sort_unstable();
    ids.dedup();
    ids.retain(|id| w.units.get(*id).is_some_and(|u| u.finished() && (u.inside.is_none() || u.harvest.home == u.inside)));
    let house = |id: &UnitId| w.units.get(*id).is_some_and(|u| rules.kind(u.kind).size.is_some());
    ids.retain(|id| !(house(id) && w.units.get(*id).is_some_and(|u| matches!(u.order(), Some(Order::Harvest(_))))));
    // A group of people and houses: the people are meant. Houses drive only when they are told alone.
    if ids.iter().any(|id| !house(id)) {
        ids.retain(|id| !house(id) || w.units.get(*id).is_some_and(|u| u.rig.packed || !rules.kind(u.kind).weapons.is_empty()));
    }
    ids
}

fn give(w: &mut World, rules: &Rules, c: &Command, order: Order, queue: bool, out: &mut Vec<Event>) {
    let ids = fit(w, rules, c);
    if ids.is_empty() {
        return;
    }
    let order = sense::on_map(&w.map, order);
    let mut why = Refusal::Target;
    let mut got: Vec<(UnitId, Order)> = Vec::new();
    for (id, o) in shared(w, rules, &ids, order, queue) {
        match w.units.get(id).map(|u| sense::sense(w, rules, (id, u), o, queue)) {
            Some(Ok(o)) => got.push((id, o)),
            Some(Err(no)) => why = no,
            None => {}
        }
    }
    let Some(first) = got.first().copied() else {
        out.push(Event::Refused { player: c.by, why });
        return;
    };
    rows::spread(w, rules, &mut got);
    for (id, o) in &got {
        put(w, rules, *id, *o, queue);
    }
    // One for the whole group: a voice and a mark on the ground.
    out.push(Event::Ordered { player: c.by, unit: first.0, order });
}

/// Who of the group does what. Most orders are for everybody; some are for one, some are shared out.
fn shared(w: &World, rules: &Rules, ids: &[UnitId], order: Order, queue: bool) -> Vec<(UnitId, Order)> {
    let all = || ids.iter().map(|id| (*id, order)).collect::<Vec<_>>();
    match order {
        Order::Build(kind, at) => {
            let place = at.middle();
            let able = ids.iter().copied().filter(|id| w.units.get(*id).is_some_and(|u| sense::builds(rules, u, kind)));
            // The nearest; among many jobs the one with the least to do.
            let one = able.min_by_key(|id| w.units.get(*id).map(|u| (if queue { jobs(u) } else { 0 }, u.at.dist2(place), *id)));
            one.map_or_else(all, |id| vec![(id, order)])
        }
        Order::Man(wreck) => {
            let Some(middle) = w.wrecks.get(wreck).map(|x| x.at) else { return all() };
            let mut wrecks: Vec<(i64, WreckId, Pos)> = w.wrecks.iter().map(|(id, x)| (x.at.dist2(middle), id, x.at)).collect();
            wrecks.retain(|x| x.1 == wreck || x.0 < i64::from(NEIGHBOURS) * i64::from(NEIGHBOURS));
            wrecks.sort_unstable_by_key(|x| (x.0, x.1));
            let mut crew: Vec<UnitId> = ids.to_vec();
            let mut given = Vec::new();
            for (_, id, at) in wrecks {
                let near = crew.iter().enumerate().filter_map(|(i, c)| {
                    let u = w.units.get(*c).filter(|_| sg_rig::may_man(w, rules, *c, id).is_ok())?;
                    Some((u.at.dist2(at), i))
                });
                if let Some((_, i)) = near.min() {
                    given.push((crew.remove(i), Order::Man(id)));
                }
            }
            // The rest: workers take it apart only when nobody can start it, everybody else comes along.
            let started = !given.is_empty();
            given.extend(crew.into_iter().map(|id| (id, if started { Order::Move(middle) } else { order })));
            given
        }
        Order::Board(into) => {
            let Some(t) = w.units.get(into) else { return all() };
            let inside: i32 = t.cargo.iter().filter_map(|c| w.units.get(*c)).map(|u| i32::from(rules.kind(u.kind).bulk)).sum();
            let mut places = i32::from(rules.kind(t.kind).holds) - inside;
            let mut near: Vec<(i64, UnitId)> =
                ids.iter().filter(|id| **id != into).filter_map(|id| Some((w.units.get(*id)?.at.dist2(t.at), *id))).collect();
            near.sort_unstable();
            let mut given = Vec::new();
            for (_, id) in near {
                let bulk = w.units.get(id).map_or(1, |u| i32::from(rules.kind(u.kind).bulk));
                given.push((id, if places >= bulk { order } else { Order::Follow(into) }));
                places -= bulk;
            }
            given
        }
        Order::Cast(ability, target) => casters(w, rules, ids, ability, target).into_iter().map(|id| (id, order)).collect(),
        _ => all(),
    }
}
fn jobs(u: &Unit) -> usize {
    u.orders.iter().filter(|o| !sense::endless(o)).count()
}

/// One bomb is enough for one target; but all dig in together.
fn casters(w: &World, rules: &Rules, ids: &[UnitId], ability: Ability, target: Target) -> Vec<UnitId> {
    let mut able: Vec<UnitId> =
        ids.iter().copied().filter(|id| w.units.get(*id).is_some_and(|u| sense::has_ability(rules, u, ability))).collect();
    let state = |id: &UnitId| w.units.get(*id).is_some_and(|u| if ability == Ability::Pack { u.rig.packed } else { u.set });
    match ability {
        // A mixed group: first all the same, only then back.
        Ability::Set | Ability::Pack => {
            if able.iter().any(|id| !state(id)) {
                able.retain(|id| !state(id));
            }
            able
        }
        Ability::Puff | Ability::Blink | Ability::MirrorStep | Ability::Sweep => able,
        _ => {
            let at = match target {
                Target::Place(p) => Some(p),
                Target::Unit(id) => w.units.get(id).map(|u| u.at),
                Target::None => None,
            };
            let need = rules.ability(ability).map_or(0, |r| r.energy * 10);
            let best = able.into_iter().min_by_key(|id| {
                w.units.get(*id).map(|u| {
                    let waits = u.orders.iter().any(|o| matches!(o, Order::Cast(a, _) if *a == ability));
                    (waits, u.energy < need, at.map_or(-i64::from(u.energy), |p| u.at.dist2(p)), *id)
                })
            });
            best.into_iter().collect()
        }
    }
}

fn put(w: &mut World, rules: &Rules, id: UnitId, order: Order, queue: bool) {
    let steps = w.units.get(id).map(|u| sense::steps(w, rules, u, order, queue)).unwrap_or_default();
    let still = |o: &Order| if let Order::Harvest(f) = o { w.fields.get(*f).is_some_and(|f| f.left > 0) } else { false };
    let Some(u) = w.units.get_mut(id) else { return };
    // A trick in passing: the way or the fight goes on afterwards. Only who settles or packs up means to stay.
    if let Order::Cast(a, _) = order
        && !matches!(a, Ability::Set | Ability::Pack)
        && !queue
    {
        if u.orders.first() == Some(&order) {
            return;
        }
        if matches!(u.orders.first(), Some(Order::Cast(..))) {
            u.orders.remove(0);
        }
        u.orders.insert(0, order);
        u.orders.truncate(MOST_ORDERS);
        u.go = Go::Stay;
        return;
    }
    // Who is taken from the salt for a job goes back to it.
    let job = matches!(order, Order::Build(..) | Order::Help(_) | Order::Mend(_) | Order::Scrap(_));
    let back = u.orders.last().copied().filter(|o| job && rules.kind(u.kind).worker && still(o));
    if !queue {
        u.orders.clear();
        u.go = Go::Stay;
    } else if u.orders.last().is_some_and(sense::endless) {
        // What never ends cannot be waited for.
        u.orders.pop();
        if u.orders.is_empty() {
            u.go = Go::Stay;
        }
    }
    if u.orders.len() + steps.len() < MOST_ORDERS {
        u.orders.extend(steps);
        u.orders.extend(back);
    }
}
