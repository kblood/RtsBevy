//! Who is free to act, and what comes of an order's thinking. `drive` says whether a blow may begin now.

use crate::{
    aim::{self, Wish},
    orders::{idle, ordered},
    think::{Mind, *},
};
use crate::think::Mind;
use sg_contract::*;

pub fn cancel(u: &mut Unit, tick: u32) {
    if let Some((nr, _, _)) = u.fight.blow.take()
        && let Some(ready) = u.fight.ready.get_mut(usize::from(nr))
    {
        *ready = tick;
    }
    u.fight.blow_at = None;
}
/// Another lane has it.
fn leave(u: &mut Unit, tick: u32) {
    cancel(u, tick);
    let f = &mut u.fight;
    (f.target, f.post, f.hint, f.on_wreck) = (None, None, None, false);
}

pub fn drive(w: &mut World, rules: &Rules, id: UnitId) -> bool {
    let tick = w.tick;
    let Some(u) = w.units.get_mut(id) else { return false };
    if u.gone.is_some() {
        return false;
    }
    if u.inside.is_some() {
        return ride(w, rules, id);
    }
    if flung(u, tick) {
        return false;
    }
    let ours = match u.order() {
        None => true,
        Some(o) => matches!(
            o,
            Order::Move(_)
                | Order::AttackMove(_)
                | Order::Attack(_)
                | Order::AttackGround(_)
                | Order::Patrol(..)
                | Order::Hold
                | Order::Follow(_)
        ),
    };
    if !ours || !u.finished() || u.rig.folding.is_some() || u.vit.fusing.is_some() {
        leave(u, tick);
        return false;
    }
    if u.busy_until > tick {
        cancel(u, tick);
        u.go = Go::Stay;
        return false;
    }
    // One order may end and the next begin in the same tick: a way over several points has no halts.
    for _ in 0..4 {
        let Some(u) = w.units.get(id) else { return false };
        let mut m = Mind {
            target: u.fight.target,
            post: u.fight.post,
            hint: u.fight.hint,
            seen_at: u.fight.seen_at,
            skip: u.fight.skip,
            busy: u.fight.busy,
            on_wreck: u.fight.on_wreck,
            go: Go::Stay,
            next: Next::Same,
        };
        let fights = match u.order().copied() {
            None => idle(w, rules, id, u, &mut m),
            Some(order) => {
                (m.post, m.hint) = (None, None);
                ordered(w, rules, id, u, order, &mut m)
            }
        };
        let Some(u) = w.units.get_mut(id) else { return false };
        let f = &mut u.fight;
        (f.target, f.post, f.hint, f.seen_at, f.skip, f.busy, f.on_wreck) =
            (m.target, m.post, m.hint, m.seen_at, m.skip, m.busy, m.on_wreck);
        if !fights {
            cancel(u, tick);
        }
        match m.next {
            Next::Same => {
                u.go = if u.fight.blow.is_some() { Go::Stay } else { m.go };
                return fights;
            }
            Next::Done => {
                u.done();
                (u.fight.on_wreck, u.fight.seen_at) = (false, None);
            }
            Next::Turn(order) => {
                if let Some(first) = u.orders.first_mut() {
                    *first = order;
                }
                u.go = Go::Stay;
            }
            Next::First(order) => {
                u.orders.insert(0, order);
                u.go = Go::Stay;
                return false;
            }
            Next::Siege(t) => {
                u.orders.insert(0, Order::Attack(t));
                u.orders.insert(0, UP_OR_DOWN);
                u.go = Go::Stay;
                return false;
            }
        }
    }
    false
}

/// Hooked, shoved or leaping: hands off until it is there, or has not got there in three seconds.
fn flung(u: &mut Unit, tick: u32) -> bool {
    let Go::Flung(to, _) = u.go else {
        u.fight.flung = None;
        return false;
    };
    let since = match u.fight.flung {
        Some((p, since)) if p == to => since,
        _ => tick,
    };
    u.fight.flung = Some((to, since));
    cancel(u, tick);
    let flies = u.at.dist(to) > ONE / 8 && tick - since < secs(3);
    if !flies {
        u.go = Go::Stay;
        u.fight.flung = None;
    }
    flies
}

/// Out of the hatches of a transport: shoots at what it reaches, wherever that drives.
fn ride(w: &mut World, rules: &Rules, id: UnitId) -> bool {
    let Some(u) = w.units.get(id) else { return false };
    let mut target = None;
    if aim::stand(w, rules, u).is_some() {
        let kit = Kit::of(w, rules, u);
        let mut m = Mind {
            target: u.fight.target,
            post: None,
            hint: None,
            seen_at: None,
            skip: None,
            busy: 0,
            on_wreck: false,
            go: Go::Stay,
            next: Next::Same,
        };
        think(w, rules, id, u, &kit, &mut m, Wish { range: kit.longest(), reached: true, leash: None, not: None });
        target = m.target;
    }
    let tick = w.tick;
    let Some(u) = w.units.get_mut(id) else { return false };
    if target.is_none() {
        leave(u, tick);
    }
    u.fight.target = target;
    target.is_some()
}
