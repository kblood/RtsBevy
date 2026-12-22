//! Abilities of single units: the Bastion's dome, Amaranth's step, the Kaleido's images, Aurora's sweep.

use crate::ground;
use sg_contract::*;

/// Opening and closing the wings.
const UNFOLD: u32 = HZ;
/// Images live so long, and stand so far from the true one.
const IMAGES: u32 = secs(20);
const BESIDE: i32 = ONE;
/// Aurora's beam: how long it is on its way, what it does before upgrades, and half its width.
const SWEEP: u32 = HZ * 3 / 2;
const SWEEP_DAMAGE: i32 = 55;
const SWEEP_WIDE: i32 = ONE / 3;
/// Shards fly out at so many parts a tick, and lie still after so many ticks at the latest.
const THROWN: i32 = ONE / 6;
const THROWN_FOR: u32 = 15;

/// Energy (whole), rest in ticks, reach; ours, in case `sg-rules` has no row for it.
fn price(rules: &Rules, a: Ability) -> (i32, u32, i32) {
    match rules.ability(a) {
        Some(r) => (r.energy, r.rest, r.reach),
        None => match a {
            Ability::Blink => (40, secs(8), 6 * ONE),
            Ability::Images => (75, secs(12), 6 * ONE),
            Ability::Sweep => (75, secs(20), 7 * ONE),
            _ => (0, 0, 0),
        },
    }
}
fn reach_of(rules: &Rules, a: Ability) -> i32 {
    price(rules, a).2.max(ONE)
}

/// The order cannot be done: say why, go on with the next.
pub fn refuse(w: &mut World, id: UnitId, why: Refusal, out: &mut Vec<Event>) {
    if let Some(u) = w.units.get_mut(id) {
        u.done();
        out.push(Event::Refused { player: u.player, why });
    }
}

/// Takes the energy and begins the rest, or takes nothing.
fn pay(w: &mut World, rules: &Rules, id: UnitId, a: Ability) -> Result<(), Refusal> {
    let (energy, rest, _) = price(rules, a);
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return Err(Refusal::Target) };
    let has = rules.kind(u.kind).energy > 0;
    if u.vit.step_ready > now || (has && u.energy < energy * 10) {
        return Err(Refusal::Energy);
    }
    if has {
        u.energy -= energy * 10;
    }
    u.vit.step_ready = now + rest;
    Ok(())
}

pub fn step(w: &mut World, rules: &Rules, out: &mut Vec<Event>) {
    let now = w.tick;
    let mut list: Vec<(UnitId, Option<Order>)> = Vec::new();
    for (id, u) in w.units.iter() {
        if !u.here() || rules.kind(u.kind).people != People::Vit {
            continue;
        }
        let ours = matches!(u.order(), Some(Order::Cast(Ability::Set | Ability::Blink | Ability::Images | Ability::Sweep, _)));
        if ours || u.vit.sweep.is_some() || (u.set && marches(u.order())) {
            list.push((id, u.order().copied()));
        }
    }
    for (id, order) in list {
        let Some(u) = w.units.get(id) else { continue };
        if u.vit.sweep.is_some() {
            if matches!(order, Some(Order::Cast(Ability::Sweep, _))) && !u.has(Affliction::Stunned, now) {
                sweep_on(w, rules, id, out);
            } else if let Some(u) = w.units.get_mut(id) {
                u.vit.sweep = None;
            }
            continue;
        }
        if u.has(Affliction::Stunned, now) || u.busy_until > now {
            continue;
        }
        let image = u.image_until.is_some();
        let done = match order {
            Some(Order::Cast(Ability::Blink, Target::Place(p))) if rules.kind(u.kind).fused_of.is_empty() => thrown(w, id, p),
            Some(Order::Cast(..)) if image => Err(Refusal::Target),
            Some(Order::Cast(Ability::Blink, Target::Place(p))) => blink(w, rules, id, p, out),
            Some(Order::Cast(Ability::Images, Target::Unit(t))) => images(w, rules, id, t, out),
            Some(Order::Cast(Ability::Sweep, Target::Place(p))) => sweep(w, rules, id, p, out),
            Some(Order::Cast(Ability::Set, _)) => {
                let able = rules.kind(u.kind).abilities.contains(&Ability::Set);
                if able { set(w, id, true, out) } else { Err(Refusal::Target) }
            }
            Some(Order::Cast(..)) | None => Err(Refusal::Target),
            // An open Bastion that is told to march closes by itself.
            Some(_) => set(w, id, false, out),
        };
        if let Err(why) = done {
            refuse(w, id, why, out);
        }
    }
}

fn marches(order: Option<&Order>) -> bool {
    matches!(
        order,
        Some(
            Order::Move(_)
                | Order::AttackMove(_)
                | Order::Patrol(..)
                | Order::Follow(_)
                | Order::Cast(Ability::MirrorStep, _)
                | Order::Board(_)
        )
    )
}

type Done = Result<(), Refusal>;

/// `told`: it is an order of its own, and done with it.
fn set(w: &mut World, id: UnitId, told: bool, out: &mut Vec<Event>) -> Done {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return Ok(()) };
    u.set = !u.set;
    u.busy_until = now + UNFOLD;
    u.play_again(Clip::Special, now);
    out.push(Event::Set { unit: id, on: u.set });
    if told {
        u.done();
    }
    Ok(())
}

/// A shard that has just broken off flies to its place. Only then: nobody else who has no such step may take one.
fn thrown(w: &mut World, id: UnitId, to: Pos) -> Done {
    let now = w.tick;
    let Some(u) = w.units.get_mut(id) else { return Ok(()) };
    if now > u.born + THROWN_FOR + 1 || u.fight.last_blow > 0 {
        return Err(Refusal::Target);
    }
    if u.at.dist2(to) <= i64::from(THROWN).pow(2) || now > u.born + THROWN_FOR {
        u.done();
    } else {
        u.go = Go::Flung(to, THROWN);
    }
    Ok(())
}

/// As far as it can in that direction, never into fog that was never lifted, a wall, or deep water.
fn blink(w: &mut World, rules: &Rules, id: UnitId, to: Pos, out: &mut Vec<Event>) -> Done {
    let Some(u) = w.units.get(id) else { return Ok(()) };
    let (from, player, moves) = (u.at, u.player, rules.kind(u.kind).moves);
    let far = from.dist(to).max(1);
    let known = w.known.get(usize::from(player.0));
    let seen = |p: Pos| {
        let tiles = known.map(|k| &k.tiles);
        ground::tile_at(&w.map, p).is_some_and(|t| tiles.and_then(|k| k.get(w.map.nr(t))).is_none_or(|x| *x > 0))
    };
    let mut step = far.min(reach_of(rules, Ability::Blink));
    let place = loop {
        let along = |a: i32, b: i32| a + (i64::from(b - a) * i64::from(step) / i64::from(far)) as i32;
        let p = Pos { x: along(from.x, to.x), y: along(from.y, to.y) };
        if ground::open(&w.map, p, moves) && seen(p) {
            break p;
        }
        step -= ONE / 4;
        if step < ONE / 2 {
            return Err(Refusal::Place);
        }
    };
    pay(w, rules, id, Ability::Blink)?;
    let now = w.tick;
    if let Some(u) = w.units.get_mut(id) {
        (u.at, u.was) = (place, place);
        if place != from {
            u.face = Pos { x: place.x - from.x, y: place.y - from.y };
            u.aim = u.face;
        }
        u.done();
        u.play_again(Clip::Special, now);
    }
    out.push(Event::Cast { ability: Ability::Blink, unit: id, player, at: from, to: place });
    out.push(Event::Stepped { from, to: place, player });
    Ok(())
}

/// Two images appear, and the true one may stand on any of the three places.
fn images(w: &mut World, rules: &Rules, id: UnitId, of: UnitId, out: &mut Vec<Event>) -> Done {
    let now = w.tick;
    let (Some(u), Some(t)) = (w.units.get(id), w.units.get(of)) else { return Err(Refusal::Target) };
    let k = rules.kind(t.kind);
    if !t.here() || t.image_until.is_some() || k.size.is_some() || w.enemies(u.player, t.player) {
        return Err(Refusal::Target);
    }
    let reach = reach_of(rules, Ability::Images);
    if gap(rules, u, t) > reach {
        if let Some(u) = w.units.get_mut(id) {
            u.go = Go::Near(of, reach * 3 / 4);
        }
        return Ok(());
    }
    let (from, player) = (u.at, u.player);
    let (at, face) = (t.at, t.face);
    // Left and right of where it looks.
    let side = ground::way_of(face) + 4;
    let far = BESIDE.max(t.radius * 2 + ONE / 8);
    let mut places = vec![at];
    for way in [side, side + 8] {
        let p = ground::out_from(at, way, far);
        places.push(if ground::clear(&w.map, at, p, k.moves) { p } else { at });
    }
    let copy = NewUnit {
        face,
        hp: (t.hp * 100 / rules.most_hp(t).max(1)).clamp(1, 100),
        orders: t.orders.iter().copied().filter(|o| !matches!(o, Order::Cast(..) | Order::Fuse)).collect(),
        image_until: Some(now + IMAGES),
        age: t.age,
        ..NewUnit::of(t.kind, player, at)
    };
    // One that is busy with something stays where it is.
    let may_change = !t.set && t.busy_until <= now && t.vit.fusing.is_none() && !matches!(t.go, Go::Flung(..));
    pay(w, rules, id, Ability::Images)?;
    let mine = if may_change { w.dice(Stream::Vit, id.0).below(3) as usize } else { 0 };
    for (i, p) in places.iter().enumerate() {
        if i != mine {
            w.ask_unit(NewUnit { at: *p, ..copy.clone() });
        } else if i > 0
            && let Some(t) = w.units.get_mut(of)
        {
            (t.at, t.was) = (*p, *p);
        }
    }
    if let Some(u) = w.units.get_mut(id) {
        u.done();
        u.play_again(Clip::Special, now);
    }
    out.push(Event::Cast { ability: Ability::Images, unit: id, player, at: from, to: at });
    Ok(())
}

fn sweep(w: &mut World, rules: &Rules, id: UnitId, to: Pos, out: &mut Vec<Event>) -> Done {
    let now = w.tick;
    let reach = reach_of(rules, Ability::Sweep);
    let Some(u) = w.units.get(id) else { return Ok(()) };
    let (at, player) = (u.at, u.player);
    let far = at.dist(to);
    if far > reach + u.radius {
        if let Some(u) = w.units.get_mut(id) {
            u.go = Go::To(to, reach * 3 / 4);
        }
        return Ok(());
    }
    pay(w, rules, id, Ability::Sweep)?;
    if let Some(u) = w.units.get_mut(id) {
        let toward = if far > 0 { Pos { x: to.x - at.x, y: to.y - at.y } } else { u.face };
        u.vit.sweep = Some(Sweep { toward, from: now, until: now + SWEEP, hit: Vec::new() });
        u.go = Go::Stay;
        u.play_again(Clip::Special, now);
    }
    out.push(Event::Cast { ability: Ability::Sweep, unit: id, player, at, to });
    Ok(())
}

/// The beam has moved on: whoever it touches now and has not yet, burns.
fn sweep_on(w: &mut World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    let Some(s) = u.vit.sweep.clone() else { return };
    let (at, player, radius) = (u.at, u.player, u.radius);
    let long = reach_of(rules, Ability::Sweep) + radius;
    let beam = s.beam(now);
    let size = Pos::default().dist(beam).max(1);
    let point = |d: Pos| Pos {
        x: at.x + (i64::from(d.x) * i64::from(long) / i64::from(size)) as i32,
        y: at.y + (i64::from(d.y) * i64::from(long) / i64::from(size)) as i32,
    };
    let end = point(beam);
    let weapon = Weapon { shot: ShotKind::Beam, damage: SWEEP_DAMAGE, ..Weapon::default() };
    let damage = rules.damage_of(u, w.player(player), &weapon);
    let mut hits: Vec<UnitId> = Vec::new();
    for other in w.around(at, long) {
        let Some(o) = w.units.get(other) else { continue };
        let wide = i64::from(o.radius + SWEEP_WIDE);
        if o.here()
            && !o.has(Affliction::Domed, now)
            && w.enemies(player, o.player)
            && !s.hit.contains(&other)
            && ground::off_line2(o.at, at, end) <= wide * wide
        {
            hits.push(other);
        }
    }
    for who in &hits {
        w.asks.hurt.push(Hurt { who: *who, by: player, by_unit: Some(id), damage, pure: false });
    }
    // Drawn as single rays, so that pictures need not know how the beam runs.
    if (now - s.from).is_multiple_of(2) {
        out.push(Event::Jump { shot: ShotKind::Beam, from: at, to: end });
    }
    let Some(u) = w.units.get_mut(id) else { return };
    (u.face, u.aim, u.go, u.busy_until) = (beam, beam, Go::Stay, now + 1);
    if now >= s.until {
        u.vit.sweep = None;
        u.done();
    } else if let Some(s) = u.vit.sweep.as_mut() {
        s.hit.append(&mut hits);
    }
}
