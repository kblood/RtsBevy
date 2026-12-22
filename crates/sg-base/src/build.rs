//! How the three peoples build. All of them bring a worker to the place; the price is taken when it begins.
//! Rigfolk: a Mule stays at work, two more may help. Brine: the Siphon becomes the building. Vitrine: the Gleaner sets it down and goes.

use crate::{ask, pace, refuse, work};
use sg_contract::*;

/// How far from the edge of a building a worker works.
const REACH: i32 = ONE;
/// Waits so long at the place for salt that is still on its way, and for those who stand there to go.
const WAIT_GOODS: u32 = secs(8);
const WAIT_ROOM: u32 = secs(5);
/// So long without getting nearer: there is no way.
const NO_WAY: u32 = secs(5);
/// Two more Mules at one site each bring so many percent.
const HELPERS: usize = 2;
const HELP: u32 = 50;

pub(crate) fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let mut workers = Vec::new();
    let mut sites = Vec::new();
    for (id, u) in w.units.iter() {
        if u.gone.is_some() {
            continue;
        }
        if u.base.site.is_some() {
            sites.push(id);
        } else if u.inside.is_none() && rules.kind(u.kind).size.is_none() {
            // Wagons of the Rigfolk that shall unfold are `rig`'s.
            match u.order() {
                Some(Order::Build(kind, at)) => workers.push((id, Some((*kind, *at)), None)),
                Some(Order::Help(site)) => workers.push((id, None, Some(*site))),
                _ => {}
            }
        }
    }
    let mut hands: Vec<(UnitId, UnitId)> = Vec::new();
    for (id, place, site) in workers {
        if let Some((kind, at)) = place {
            begin(w, rules, out, id, kind, at);
        } else if let Some(site) = site
            && help(w, rules, out, id, site)
        {
            hands.push((site, id));
        }
    }
    for id in sites {
        grow(w, rules, out, id, &hands);
    }
}

/// The building order is over, done or not. What comes next is in the orders, or `harvest` sends it back to its salt.
/// Whoever has built a pump goes to work in it instead, unless its player has said otherwise.
fn leave(w: &mut World, id: UnitId, pump: Option<FieldId>) {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return };
    u.base.trying = None;
    u.done();
    let salt = match u.orders[..] {
        [] => true,
        [Order::Harvest(f)] => u.harvest.field == Some(f),
        _ => false,
    };
    if let (true, Some(f)) = (salt, pump) {
        u.orders = vec![Order::Harvest(f)];
    }
    if u.clip == Clip::Work {
        u.play(Clip::Idle, now);
    }
}
fn give_up(w: &mut World, out: &mut Vec<Event>, id: UnitId, why: Refusal) {
    if let Some(by) = w.units.get(id).map(|u| u.player) {
        refuse(w, out, by, why);
        leave(w, id, None);
    }
}

/// `Order::Build`, from the first step until the site stands there.
fn begin(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, kind: KindId, tile: Tile) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let (by, at, own) = (u.player, u.at, u.kind);
    let Some((k, size)) = rules.kinds.get(usize::from(kind.0)).and_then(|k| k.size.map(|s| (k, s))) else {
        return give_up(w, out, id, Refusal::Target);
    };
    if k.made_by != Some(own) {
        return give_up(w, out, id, Refusal::Target);
    }
    let middle = middle_of(tile, size);
    // Somebody of ours has already begun here: the others of a group.
    if let Some(site) = standing(w, by, kind, middle) {
        let help = k.people == People::Rig && w.units.get(site).is_some_and(|s| !s.finished());
        return match w.units.get_mut(id) {
            Some(u) if help => {
                u.base.trying = None;
                if let Some(o) = u.orders.first_mut() {
                    *o = Order::Help(site);
                }
            }
            _ => leave(w, id, None),
        };
    }
    if w.asks.units.iter().any(|n| n.player == by && n.kind == kind && n.at == middle) {
        return;
    }
    let before = w.units.get(id).and_then(|u| u.base.trying).filter(|t| (t.kind, t.at) == (kind, tile));
    let mut t = before.unwrap_or(Trying { kind, at: tile, ..Trying::default() });
    // Says at once that it can't be, not only after a long walk; and looks again on the way.
    if before.is_none() || (now + id.0).is_multiple_of(HZ / 2) {
        let needs = match ask::may_make(w, rules, by, kind) {
            // Goods may still come in until it is there.
            Err(Refusal::Salt | Refusal::Glow) => Ok(()),
            other => other,
        };
        if let Err(why) = needs.and_then(|()| ask::ground(w, rules, by, kind, tile)) {
            return give_up(w, out, id, why);
        }
    }
    // The circle holds the corners of the building, so nobody stops on the ground it will cover. But not from the foot of a cliff.
    let near = i32::from(size.0.max(size.1)) * ONE / 2 + REACH * 9 / 10;
    let level = |p: Pos| w.map.get(p.tile()).map(|c| (c.level, c.ramp));
    let same = level(at).is_some_and(|c| c.1 || level(middle).is_some_and(|m| m.0 == c.0));
    let beside = same && ask::outside(at, middle, size) <= REACH * 3 / 2 && t.stuck > HZ / 2;
    let there = beside || (same && at.dist(middle) <= near + ONE / 8);
    let go = Go::To(middle, if same { near } else { ONE / 2 });
    if let Some(u) = w.units.get_mut(id) {
        if !there {
            let still = u.walk.stuck > 0 || (u.go == go && u.walk.there);
            t.stuck = if still { t.stuck + 1 } else { 0 };
        }
        u.go = if there { Go::Stay } else { go };
        u.base.trying = Some(t);
    }
    if !there {
        if t.stuck > NO_WAY {
            give_up(w, out, id, Refusal::Reach);
        }
        return;
    }
    if let Err(why) = ask::may_build(w, rules, by, kind, tile) {
        return give_up(w, out, id, why);
    }
    match ask::may_make(w, rules, by, kind) {
        Ok(()) => {}
        Err(why @ (Refusal::Salt | Refusal::Glow)) => {
            // Once when it comes and once when it goes; not all the time.
            if t.goods == 0 || t.goods >= WAIT_GOODS {
                refuse(w, out, by, why);
            }
            if t.goods >= WAIT_GOODS {
                return leave(w, id, None);
            }
            t.goods += 1;
            return note(w, id, t);
        }
        Err(why) => return give_up(w, out, id, why),
    }
    let used_up = k.people == People::Brine;
    if !clear(w, rules, id, middle, size, used_up, t.crowd) {
        t.crowd += 1;
        return if t.crowd > WAIT_ROOM { give_up(w, out, id, Refusal::Place) } else { note(w, id, t) };
    }
    if !w.player_mut(by).pay(k.salt, k.glow) {
        return;
    }
    w.ask_unit(NewUnit { site: true, ..NewUnit::of(kind, by, middle) });
    match k.people {
        // The order stays until the site has an id, in the next tick.
        People::Rig => {}
        People::Brine => {
            if let Some(u) = w.units.get_mut(id) {
                u.gone = Some(Gone::Used);
            }
        }
        People::Vit => leave(w, id, None),
    }
}
fn note(w: &mut World, id: UnitId, t: Trying) {
    if let Some(u) = w.units.get_mut(id) {
        u.base.trying = Some(t);
    }
}
/// A building of this player and kind with exactly this middle.
fn standing(w: &World, by: PlayerId, kind: KindId, middle: Pos) -> Option<UnitId> {
    w.around(middle, 0).into_iter().find(|id| {
        w.units.get(*id).is_some_and(|u| u.player == by && u.kind == kind && u.at == middle && u.gone.is_none() && !u.rig.packed)
    })
}

/// Own ones step aside. True when nobody stands on the ground any more.
fn clear(w: &mut World, rules: &Rules, id: UnitId, middle: Pos, size: (u8, u8), itself: bool, waited: u32) -> bool {
    let all = ask::in_way(w, rules, middle, size, itself.then_some(id));
    if all.is_empty() {
        return true;
    }
    let by = w.units.get(id).map(|u| u.player);
    let mut taken = Vec::new();
    for other in all {
        let Some(u) = w.units.get(other) else { continue };
        let Some(to) = beside(w, u, middle, size, &taken) else { continue };
        taken.push(to);
        let Some(u) = w.units.get_mut(other) else { continue };
        if other == id {
            u.go = Go::To(to.middle(), ONE / 8);
        } else if Some(u.player) == by && waited.is_multiple_of(HZ) && !u.set && !matches!(u.order(), Some(Order::Move(_))) {
            // In front of what it was doing; it goes on with that afterwards.
            u.orders.insert(0, Order::Move(to.middle()));
        }
    }
    false
}
/// The nearest free tile that the building will not cover.
fn beside(w: &World, u: &Unit, middle: Pos, size: (u8, u8), taken: &[Tile]) -> Option<Tile> {
    let level = w.map.get(u.at.tile())?.level;
    let (wide, high) = (i32::from(size.0) + 4, i32::from(size.1) + 4);
    let (x0, y0) = ((middle.x - wide * ONE / 2) / ONE, (middle.y - high * ONE / 2) / ONE);
    let tiles = (y0..y0 + high).flat_map(|y| (x0..x0 + wide).map(move |x| (x, y))).filter_map(|(x, y)| w.map.at(x, y));
    tiles
        .filter(|t| !taken.contains(t) && w.map.walkable(*t) && w.map[*t].level == level)
        .filter(|t| ask::outside(t.middle(), middle, size) >= u.radius)
        .min_by_key(|t| t.middle().dist2(u.at))
}
/// `Order::Help`. True when it is at work in this tick.
fn help(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, site: UnitId) -> bool {
    let now = w.tick;
    let (Some(u), Some(s)) = (w.units.get(id), w.units.get(site)) else {
        leave(w, id, None);
        return false;
    };
    let k = rules.kind(s.kind);
    let friend = !w.enemies(u.player, s.player);
    if s.gone.is_some() || s.finished() || !friend || k.people != People::Rig || !rules.kind(u.kind).worker {
        // It built a pump: then it knows where to fetch from.
        let vent = w.fields.iter().find(|(_, f)| f.used_by == Some(site) && f.good == Good::Glow && s.finished()).map(|r| r.0);
        leave(w, id, vent);
        return false;
    }
    let near = gap(rules, u, s) <= REACH;
    let face = Pos { x: s.at.x - u.at.x, y: s.at.y - u.at.y };
    let Some(u) = w.units.get_mut(id) else { return false };
    if near {
        u.go = Go::Stay;
        if face != Pos::default() {
            u.face = face;
        }
        u.play(Clip::Work, now);
        return true;
    }
    u.go = Go::Near(site, REACH / 2);
    if u.walk.stuck > NO_WAY {
        give_up(w, out, id, Refusal::Reach);
    }
    false
}

/// A tick of work on a site. Health comes with the work; what an enemy has broken stays broken.
fn grow(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, hands: &[(UnitId, UnitId)]) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let k = rules.kind(u.kind);
    let mine = hands.iter().filter(|h| h.0 == id).map(|h| h.1);
    let first = mine.clone().next();
    let mut percent = pace(w, rules, u);
    if k.people == People::Rig {
        // A Mule whom the Bosun shouts at works for two.
        let hurry = |m: UnitId| if w.units.get(m).is_some_and(|m| m.has(Affliction::Overtime, now)) { 2 } else { 1 };
        let all: u32 = mine.take(1 + HELPERS).enumerate().map(|(i, m)| if i == 0 { 100 } else { HELP } * hurry(m)).sum();
        percent = percent * all / 100;
    }
    let time = k.time.max(1);
    let start = (k.hp / 10).max(1);
    let health = |done: u32| start + (i64::from(k.hp - start) * i64::from(done.min(time)) / i64::from(time)) as i32;
    let Some(u) = w.units.get_mut(id) else { return };
    let Some(site) = &mut u.base.site else { return };
    site.by = first;
    let before = site.done;
    site.done = (before + work(now, percent)).min(time);
    let after = site.done;
    u.hp = (u.hp + health(after) - health(before)).min(k.hp);
    u.play(Clip::Build, now);
    if after >= time {
        u.base.site = None;
        u.play(Clip::Idle, now);
        out.push(Event::Built { unit: id, kind: u.kind, player: u.player, at: u.at });
    }
}
