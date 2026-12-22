//! Every building of the Rigfolk is a wagon: it folds up, drives, and unfolds somewhere else. And its Overtime.

use crate::ground::spot;
use sg_base::may_build;
use sg_contract::*;

/// To fold up or to unfold; with `greased_hinges` half of it.
const FOLD: u32 = secs(4);
/// One more third of all damage while it is packed.
const PACKED_PART: i32 = 3;
/// A packed building is narrower than one that stands, in percent, so that it gets through a pass.
const PACKED_RADIUS: i32 = 65;
/// Overtime: percent of the health a second, and at which percent it stops by itself.
const WEAR: i32 = 1;
const WORN: i32 = 25;
/// Unfolds from this near; the last bit it rolls while it opens.
const AT: i32 = ONE / 2;
/// Doesn't get any nearer: unfolds all the same when it is this near, or gives up later.
const NEARLY: i32 = 2 * ONE;
const STUCK: u32 = secs(3);
const LOST: u32 = secs(10);
/// Without a place it looks so many tiles round itself.
const LOOK: i32 = 4;

/// Ticks this player's buildings need to fold up or to unfold; it ends at `RigPart::folding`.
pub fn fold_time(rules: &Rules, by: &Player) -> u32 {
    if by.knows(rules, "greased_hinges") { FOLD / 2 } else { FOLD }
}
/// Can this kind fold up?
pub fn packs(k: &Kind) -> bool {
    k.people == People::Rig && k.size.is_some()
}
/// Is there any use for `What::Overtime` here, now? For the button.
pub fn overtime_can(rules: &Rules, u: &Unit) -> bool {
    packs(rules.kind(u.kind)) && u.finished() && !u.rig.packed && u.rig.folding.is_none() && u.hp > worn(rules, u)
}
fn worn(rules: &Rules, u: &Unit) -> i32 {
    rules.most_hp(u) * WORN / 100
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    for c in w.now.iter().filter(|c| c.what == What::Overtime).cloned().collect::<Vec<_>>() {
        overtime(w, rules, &c);
    }
    let wagons = w.units.iter().filter(|(_, u)| u.gone.is_none() && packs(rules.kind(u.kind)) && u.finished());
    for id in wagons.map(|r| r.0).collect::<Vec<_>>() {
        if w.units.get(id).and_then(|u| u.rig.folding).is_some_and(|t| t <= now) {
            folded(w, rules, id);
        }
        follow_order(w, rules, out, id);
        wear(w, rules, id);
    }
}

fn overtime(w: &mut World, rules: &Rules, c: &Command) {
    let ids: Vec<UnitId> = w.own(c).into_iter().filter(|id| w.units.get(*id).is_some_and(|u| overtime_can(rules, u))).collect();
    // A mixed group is first brought to work together.
    let on = ids.iter().any(|id| w.units.get(*id).is_some_and(|u| !u.rig.overtime));
    for id in ids {
        if let Some(u) = w.units.get_mut(id) {
            u.rig.overtime = on;
        }
    }
}
fn wear(w: &mut World, rules: &Rules, id: UnitId) {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return };
    // Under the tarp no gun shoots.
    if u.rig.packed || u.rig.folding.is_some() {
        for r in &mut u.fight.ready {
            *r = (*r).max(now + 2);
        }
        u.rig.hp_was = u.hp;
    }
    if !u.rig.overtime || !(now + id.0).is_multiple_of(HZ) {
        return;
    }
    let mut loss = (rules.most_hp(u) * WEAR / 100).max(1);
    if !rules.kind(u.kind).weapons.is_empty() {
        // The ailment makes the gun faster, and takes two of the health itself.
        loss = (loss - 2).max(0);
        let ail = Ailment { what: Affliction::Overtime, until: now + HZ + 2, by: u.player };
        w.asks.ail.push((id, ail));
    }
    u.hp = (u.hp - loss).max(1);
    if u.hp <= worn(rules, u) {
        u.rig.overtime = false;
    }
}

/// The time is over: it is folded, or it stands.
fn folded(w: &mut World, rules: &Rules, id: UnitId) {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return };
    let k = rules.kind(u.kind);
    let (at, closing) = (u.at, u.rig.closing);
    u.rig.folding = None;
    u.rig.closing = false;
    u.rig.packed = closing;
    u.walk.stuck = 0;
    if closing {
        u.radius = k.radius * PACKED_RADIUS / 100;
    }
    u.play(Clip::Idle, now);
    if matches!(u.order(), Some(Order::Cast(Ability::Pack, t)) if !closing || *t == Target::None) {
        u.done();
    }
    if closing && let Some(size) = k.size {
        w.block(at, size, false);
    }
    // Its Mules have come along and go on.
    if !closing && let Some(vent) = w.fields.iter().find(|(_, f)| f.used_by == Some(id)).map(|r| r.0) {
        for (_, x) in w.units.iter_mut().filter(|(_, x)| x.orders == [Order::Follow(id)] && rules.kind(x.kind).worker) {
            x.orders = vec![Order::Harvest(vent)];
        }
    }
}

fn follow_order(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId) {
    let Some(u) = w.units.get(id) else { return };
    let (order, busy, packed) = (u.order().copied(), u.rig.folding.is_some(), u.rig.packed);
    let (kind, player, at) = (u.kind, u.player, u.at);
    let Some(size) = rules.kind(kind).size else { return };
    let middle = |p: Pos| {
        let half = |v: i32, n: u8| (v + if n.is_multiple_of(2) { ONE / 2 } else { 0 }).max(0);
        Pos { x: half(p.x, size.0), y: half(p.y, size.1) }.tile()
    };
    match order {
        Some(Order::Cast(Ability::Pack, to)) if !busy => match (packed, to) {
            (false, _) => fold(w, rules, id, out),
            (true, Target::Place(p)) => unfold_at(w, rules, out, id, middle(p)),
            (true, Target::Unit(_)) => finish(w, id, None, out),
            (true, Target::None) => match place_near(w, rules, player, kind, middle(at)) {
                Some(t) => set_first(w, id, Order::Build(kind, t)),
                None => finish(w, id, Some(Refusal::Place), out),
            },
        },
        Some(Order::Build(k, t)) if !busy => {
            if k != kind || (!packed && middle_of(t, size) == at) {
                finish(w, id, None, out);
            } else if packed {
                unfold_at(w, rules, out, id, t);
            } else if !overlaps(tile_of_middle(at, size), t, size)
                && let Err(why) = may_build(w, rules, player, kind, t)
            {
                finish(w, id, Some(why), out);
            } else {
                fold(w, rules, id, out);
            }
        }
        // Sent away while it stands (or unfolds): first it packs up.
        Some(Order::Move(_) | Order::AttackMove(_) | Order::Follow(_) | Order::Patrol(..)) if !packed => {
            if let Some(u) = w.units.get_mut(id) {
                u.orders.insert(0, Order::Cast(Ability::Pack, Target::None));
            }
            if !busy {
                fold(w, rules, id, out);
            }
        }
        _ => {}
    }
}
fn set_first(w: &mut World, id: UnitId, order: Order) {
    if let Some(first) = w.units.get_mut(id).and_then(|u| u.orders.first_mut()) {
        *first = order;
    }
}
fn finish(w: &mut World, id: UnitId, why: Option<Refusal>, out: &mut Vec<Event>) {
    if let Some(u) = w.units.get_mut(id) {
        u.done();
        out.extend(why.map(|why| Event::Refused { player: u.player, why }));
    }
}
fn overlaps(a: Tile, b: Tile, size: (u8, u8)) -> bool {
    a.x.abs_diff(b.x) < size.0 && a.y.abs_diff(b.y) < size.1
}
/// The nearest tile round `from` where it may stand.
fn place_near(w: &World, rules: &Rules, by: PlayerId, kind: KindId, from: Tile) -> Option<Tile> {
    let near = (-LOOK..=LOOK).flat_map(|y| (-LOOK..=LOOK).map(move |x| (x * x + y * y, y, x)));
    let mut near: Vec<(i32, i32, i32)> = near.collect();
    near.sort_unstable();
    let mut tiles = near.into_iter().filter_map(|(_, y, x)| w.map.at(i32::from(from.x) + x, i32::from(from.y) + y));
    tiles.find(|t| may_build(w, rules, by, kind, *t).is_ok())
}

fn fold(w: &mut World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(time) = w.units.get(id).map(|u| fold_time(rules, w.player(u.player))) else { return };
    let Some(u) = w.units.get_mut(id) else { return };
    u.rig.folding = Some(now + time);
    u.rig.closing = true;
    u.rig.overtime = false;
    u.go = Go::Stay;
    u.play_again(Clip::Build, now);
    let (at, radius) = (u.at, u.radius);
    out.push(Event::Packed { unit: id, open: false });
    let mut vents = Vec::new();
    for (vent, f) in w.fields.iter_mut().filter(|(_, f)| f.used_by == Some(id)) {
        f.used_by = None;
        vents.push(vent);
    }
    // Whoever is at work inside must get out first.
    let inside: Vec<UnitId> = w.units.iter().filter(|(_, x)| x.inside == Some(id)).map(|r| r.0).collect();
    for (i, one) in inside.into_iter().enumerate() {
        let small = w.units.get(one).map_or(0, |x| x.radius);
        let p = spot(&w.map, at, i, radius + small, Moves::Foot).unwrap_or(at);
        if let Some(x) = w.units.get_mut(one) {
            (x.inside, x.at, x.was) = (None, p, p);
        }
    }
    // The Mules of a pump drive along behind it.
    for (_, x) in w.units.iter_mut() {
        if matches!(x.order(), Some(Order::Harvest(f)) if vents.contains(f)) {
            x.orders = vec![Order::Follow(id)];
            x.go = Go::Stay;
        }
    }
}

/// Drives to that tile and unfolds there.
fn unfold_at(w: &mut World, rules: &Rules, out: &mut Vec<Event>, id: UnitId, t: Tile) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let k = rules.kind(u.kind);
    let (Some(size), kind, player, stuck) = (k.size, u.kind, u.player, u.walk.stuck) else { return };
    let to = middle_of(t, size);
    let left = u.at.dist(to);
    let there = left <= AT || (left <= NEARLY && stuck > STUCK);
    // Asked again now and then on the way, so that it doesn't cross the map for nothing.
    if (there || (now + id.0).is_multiple_of(HZ))
        && let Err(why) = may_build(w, rules, player, kind, t)
    {
        return finish(w, id, Some(why), out);
    }
    if !there {
        if stuck > LOST {
            return finish(w, id, Some(Refusal::Reach), out);
        }
        if let Some(u) = w.units.get_mut(id) {
            u.go = Go::To(to, AT / 2);
        }
        return;
    }
    if k.on_vent
        && let Some((_, f)) = w.fields.iter_mut().find(|(_, f)| f.good == Good::Glow && f.at == t)
    {
        f.used_by = Some(id);
    }
    let time = fold_time(rules, w.player(player));
    if let Some(u) = w.units.get_mut(id) {
        u.done();
        u.at = to;
        u.radius = k.radius;
        u.rig.packed = false;
        u.rig.closing = false;
        u.rig.folding = Some(now + time);
        u.play_again(Clip::Build, now);
    }
    w.block(to, size, true);
    out.push(Event::Packed { unit: id, open: true });
}

/// A building that comes back from its wreck: on its wheels, so it needs no free ground. `World::put` would block the tiles.
pub fn put_packed(w: &mut World, rules: &Rules, n: NewUnit) {
    let k = rules.kind(n.kind);
    let mut u = Unit {
        kind: n.kind,
        player: n.player,
        at: n.at,
        was: n.at,
        face: n.face,
        aim: n.face,
        born: w.tick,
        hp: (k.hp * n.hp / 100).max(1),
        orders: n.orders,
        clip: Clip::Idle,
        clip_from: w.tick,
        radius: k.radius * PACKED_RADIUS / 100,
        ..Unit::default()
    };
    u.fight.ready = vec![0; k.weapons.len()];
    u.rig.packed = true;
    u.rig.hp_was = u.hp;
    w.units.add(u);
}

/// Packed ones take a third more; and nothing that stands or folds rolls away.
pub fn after_fight(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    for (id, u) in w.units.iter_mut() {
        let k = rules.kind(u.kind);
        if !packs(k) {
            continue;
        }
        if !u.rig.packed {
            u.go = Go::Stay;
        } else if u.gone.is_none() && u.hp < u.rig.hp_was {
            u.hp -= (u.rig.hp_was - u.hp) / PACKED_PART;
            if u.hp <= 0 {
                let by = u.fight.last_hurt_by.unwrap_or(u.player);
                u.gone = Some(Gone::Killed(by));
                out.push(Event::Fell { unit: id, kind: u.kind, player: u.player, by, at: u.at, face: u.face, age: u.age });
            }
        }
    }
}
