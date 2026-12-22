//! Queues: units and upgrades.

use crate::{ask, exit, pace, work};
use sg_contract::*;

/// Places in a queue, and eggs in a pool.
pub const QUEUE: usize = 5;
pub const EGGS: usize = 8;
/// One round of the clip `work`.
const BUSY: u32 = secs(3);

/// Eggs, or one after the other?
pub(crate) fn lays(rules: &Rules, building: &Unit, what: &Making) -> bool {
    matches!(what, Making::Unit(_)) && rules.kind(building.kind).people == People::Brine
}
/// For buttons: a building that makes units shows no upgrades, so one number for both will do.
pub(crate) fn free_places(rules: &Rules, u: &Unit) -> usize {
    if u.rig.packed || u.rig.folding.is_some() {
        return 0;
    }
    let queue = QUEUE.saturating_sub(u.base.queue.len());
    if rules.kind(u.kind).people == People::Brine { queue.min(EGGS.saturating_sub(u.brine.eggs.len())) } else { queue }
}

/// Puts one into the queue (or lays the egg) and takes the price.
pub(crate) fn begin(w: &mut World, rules: &Rules, id: UnitId, what: Making) -> Result<(), Refusal> {
    let now = w.tick;
    let u = w.units.get(id).ok_or(Refusal::Needs)?;
    let by = u.player;
    if u.rig.packed || u.rig.folding.is_some() || !u.finished() {
        return Err(Refusal::Needs);
    }
    let lays = lays(rules, u, &what);
    if if lays { u.brine.eggs.len() >= EGGS } else { u.base.queue.len() >= QUEUE } {
        return Err(Refusal::Queue);
    }
    let price = ask::price_of(w, rules, by, &what);
    let mut takes = 0;
    if let Making::Unit(kind) = &what {
        ask::room(w.player(by), rules, *kind)?;
        takes = crate::room_of(rules, *kind);
    }
    ask::pays(w.player(by), price)?;
    let p = w.player_mut(by);
    p.pay(price.0, price.1);
    p.room_used += takes;
    if let Some(u) = w.units.get_mut(id) {
        match what {
            Making::Unit(kind) if lays => u.brine.eggs.push((kind, now + rules.kind(kind).time)),
            what => u.base.queue.push(what),
        }
    }
    Ok(())
}
/// Takes it out again and gives the whole price back.
pub(crate) fn cancel(w: &mut World, rules: &Rules, id: UnitId, place: usize) -> bool {
    let Some(u) = w.units.get_mut(id) else { return false };
    let by = u.player;
    let eggs = u.brine.eggs.len();
    let what = if place < eggs {
        Making::Unit(u.brine.eggs.remove(place).0)
    } else if place - eggs < u.base.queue.len() {
        if place == eggs {
            u.base.done = 0;
        }
        u.base.queue.remove(place - eggs)
    } else {
        return false;
    };
    let (salt, glow) = ask::price_of(w, rules, by, &what);
    let p = w.player_mut(by);
    p.salt += salt;
    p.glow += glow;
    if let Making::Unit(kind) = what {
        p.room_used -= crate::room_of(rules, kind);
    }
    true
}

fn time_of(rules: &Rules, what: &Making) -> u32 {
    match what {
        Making::Unit(k) => rules.kind(*k).time,
        Making::Upgrade(u) => rules.upgrades.get(usize::from(u.0)).map_or(0, |u| u.time),
    }
    .max(1)
}
/// How far the first in the queue is, or a site; 0 to 100. For bars.
pub fn percent_done(rules: &Rules, u: &Unit) -> Option<u32> {
    let (done, time) = match (&u.base.site, u.base.queue.first()) {
        (Some(s), _) => (s.done, rules.kind(u.kind).time.max(1)),
        (_, Some(m)) => (u.base.done, time_of(rules, m)),
        _ => return None,
    };
    Some((done.min(time) as u64 * 100 / u64::from(time)) as u32)
}

/// A house where something is being made looks busy. Pumps and Reefs are `harvest`'s, wagons on the road `rig`'s, towers `fight`'s.
fn look_busy(w: &mut World, rules: &Rules) {
    let now = w.tick;
    for (_, u) in w.units.iter_mut() {
        let k = rules.kind(u.kind);
        let mine = k.size.is_some() && (k.main || k.made_by.is_some()) && !k.on_vent && k.weapons.is_empty();
        if !mine || !u.finished() || u.gone.is_some() || u.rig.packed || u.rig.folding.is_some() {
            continue;
        }
        let busy = !u.base.stuck && !(u.base.queue.is_empty() && u.brine.eggs.is_empty());
        if busy && u.clip == Clip::Idle {
            u.play(Clip::Work, now);
        } else if !busy && u.clip == Clip::Work && now >= u.clip_from + BUSY {
            u.play(Clip::Idle, now);
        }
    }
}

pub(crate) fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    look_busy(w, rules);
    let at_work = |u: &Unit| u.gone.is_none() && u.finished() && (!u.base.queue.is_empty() || u.base.stuck);
    let all: Vec<UnitId> = w.units.iter().filter(|(_, u)| at_work(u)).map(|r| r.0).collect();
    for id in all {
        let Some(u) = w.units.get(id) else { continue };
        let (by, k) = (u.player, rules.kind(u.kind));
        let Some(first) = u.base.queue.first().cloned() else {
            if let Some(u) = w.units.get_mut(id) {
                (u.base.stuck, u.base.done) = (false, 0);
            }
            continue;
        };
        // Glass doesn't melt in the dark. The main building has its own light, or nobody could ever get out of it.
        let p = w.player(by);
        let dark = k.people == People::Vit && !k.main && p.room_used > p.room;
        if dark || u.rig.packed || u.rig.folding.is_some() {
            if let Some(u) = w.units.get_mut(id) {
                u.base.stuck = dark;
            }
            continue;
        }
        let time = time_of(rules, &first);
        let done = u.base.done + work(now, pace(w, rules, u));
        let ripe = done >= time;
        let came = ripe
            && match first {
                Making::Unit(kind) => send(w, rules, id, kind),
                Making::Upgrade(up) => {
                    learn(w, out, by, up);
                    true
                }
            };
        if let Some(u) = w.units.get_mut(id) {
            u.base.stuck = ripe && !came;
            u.base.done = if came { 0 } else { done.min(time) };
            if came {
                u.base.queue.remove(0);
            }
        }
    }
}
/// Out of the door with a whole brood. False when there is no way out.
fn send(w: &mut World, rules: &Rules, id: UnitId, kind: KindId) -> bool {
    let Some(b) = w.units.get(id) else { return false };
    let mut taken = Vec::new();
    for _ in 0..rules.kind(kind).brood.max(1) {
        match exit::way_out(w, rules, b, kind, &taken) {
            Some(t) => taken.push(t),
            None => break,
        }
    }
    let Some(first) = taken.first().copied() else { return false };
    taken.resize(usize::from(rules.kind(kind).brood.max(1)), first);
    let orders = exit::marching_orders(w, rules, b, kind);
    let (by, from) = (b.player, b.at);
    for t in &taken {
        let at = t.middle();
        let face = Pos { x: at.x - from.x, y: at.y - from.y };
        w.ask_unit(NewUnit { face, orders: orders.clone(), ..NewUnit::of(kind, by, at) });
    }
    if let Some(b) = w.units.get_mut(id) {
        b.base.sent.extend(taken.iter().map(|t| (kind, t.middle())));
    }
    true
}
fn learn(w: &mut World, out: &mut Vec<Event>, by: PlayerId, up: UpgradeId) {
    let nr = usize::from(up.0);
    let p = w.player_mut(by);
    if p.learnt.len() <= nr {
        p.learnt.resize(nr + 1, 0);
    }
    p.learnt[nr] += 1;
    let level = p.learnt[nr];
    out.push(Event::Learnt { player: by, upgrade: up, level });
}
