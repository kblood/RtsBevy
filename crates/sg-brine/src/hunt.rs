//! Two who throw themselves at the enemy: the Urchin bursts, the Courser leaps over the front into the rear.

use crate::beasts::{Beasts, all_of, beyond, bite, free, prey, way};
use sg_contract::*;

/// From edge to edge: near enough to burst.
const TOUCH: i32 = ONE / 4;
/// When the weapon says nothing about it.
const BURST: i32 = ONE * 3 / 2;

/// From edge to edge.
const LEAP_LEAST: i32 = ONE * 5 / 4;
const LEAP_MOST: i32 = ONE * 5;
/// Parts a tick: 12 tiles a second.
const LEAP_SPEED: i32 = 12 * ONE / HZ as i32;
const LEAP_RESTS: u32 = secs(8);
/// Who shoots further than this stands in the rear.
const FAR_SHOT: i32 = ONE * 5 / 2;
/// Landing in the middle of them frightens the one it is after.
const FRIGHT: u32 = 30;

pub fn step(w: &mut World, rules: &Rules, b: &Beasts, out: &mut Vec<Event>) {
    for id in all_of(w, b.urchin) {
        if touches(w, rules, id) {
            burst(w, rules, id, 100, out);
            let Some(u) = w.units.get_mut(id) else { continue };
            u.gone = Some(Gone::Used);
            u.hp = 0;
            out.push(Event::Fell { unit: id, kind: u.kind, player: u.player, by: u.player, at: u.at, face: u.face, age: u.age });
        }
    }
    for id in all_of(w, b.courser) {
        courser(w, rules, id, out);
    }
}
pub fn fallen(w: &mut World, rules: &Rules, b: &Beasts, out: &mut Vec<Event>) {
    let shot: Vec<UnitId> = w
        .units
        .iter()
        .filter(|(_, u)| u.kind == b.urchin && u.inside.is_none() && u.image_until.is_none() && matches!(u.gone, Some(Gone::Killed(_))))
        .map(|r| r.0)
        .collect();
    for id in shot {
        // Shot on the way it bursts, too, but only half as hard: shoot early.
        burst(w, rules, id, 50, out);
    }
    // `fight` may have thought of another way in the meantime; in the air there is none.
    for id in all_of(w, b.courser) {
        if let Some(u) = w.units.get_mut(id)
            && let Some((_, until)) = u.brine.leaping
            && let Some(land) = u.brine.leap_to
            && until > w.tick
        {
            u.go = Go::Flung(land, LEAP_SPEED);
        }
    }
}

/// Is there something to burst at? On the way of a plain Move it rolls past everybody.
fn touches(w: &World, rules: &Rules, id: UnitId) -> bool {
    let Some(u) = w.units.get(id) else { return false };
    if !free(u, w.tick) || u.image_until.is_some() || matches!(u.order(), Some(Order::Move(_) | Order::Board(_) | Order::Follow(_))) {
        return false;
    }
    let near = |id: UnitId| w.units.get(id).is_some_and(|v| v.here() && w.enemies(u.player, v.player) && w.gap(rules, u, v) <= TOUCH);
    // Only the one it is after: it isn't wasted on the first who stands in the way.
    match (u.order(), u.fight.target) {
        (Some(Order::Attack(t)), _) => near(*t),
        (_, Some(t)) if near(t) => true,
        _ => prey(w, rules, u.player, u.at, u.radius + TOUCH).iter().any(|p| w.units.get(*p).is_some_and(|v| w.sees(u.player, v))),
    }
}
fn burst(w: &mut World, rules: &Rules, id: UnitId, percent: i32, out: &mut Vec<Event>) {
    let Some(u) = w.units.get(id) else { return };
    let Some(weapon) = rules.kind(u.kind).weapons.first() else { return };
    let wide = if weapon.splash > 0 { weapon.splash } else { BURST };
    let (by, at) = (u.player, u.at);
    let mut hurt = Vec::new();
    for id in w.around(at, u.radius + wide) {
        let Some(v) = w.units.get(id) else { continue };
        if !v.here() || !w.enemies(by, v.player) || rules.kind(v.kind).flies {
            continue;
        }
        // Full for those it touches, half at the rim.
        let near = w.gap(rules, u, v).min(wide);
        let part = 100 - 50 * near / wide.max(1);
        hurt.push((id, bite(w, rules, u, weapon, v) * percent / 100 * part / 100));
    }
    let most = hurt.iter().map(|h| h.1).max().unwrap_or(0);
    out.push(Event::Hit { shot: ShotKind::Spines, at, high: false, splash: wide, on: None, damage: most, shield: false });
    for (who, damage) in hurt {
        w.asks.hurt.push(Hurt { who, by, by_unit: Some(id), damage: damage.max(1), pure: false });
    }
}

fn courser(w: &mut World, rules: &Rules, id: UnitId, out: &mut Vec<Event>) {
    let now = w.tick;
    let Some(u) = w.units.get(id) else { return };
    if let Some((whom, until)) = u.brine.leaping {
        if now >= until {
            landed(w, rules, id, whom, out);
        }
        return;
    }
    // Looking costs something: four times a second is enough.
    let fights = u.fight.target.is_some() || matches!(u.order(), Some(Order::Attack(_)));
    if !fights || !(now + id.0).is_multiple_of(5) || now < u.brine.leap_ready || !free(u, now) || u.has(Affliction::Held, now) {
        return;
    }
    let whom = match u.order() {
        Some(Order::Attack(t)) => Some(*t),
        None | Some(Order::AttackMove(_) | Order::Patrol(..)) => rear(w, rules, u),
        _ => None,
    };
    let Some((whom, land)) = whom.and_then(|t| landing(w, rules, u, t).map(|p| (t, p))) else { return };
    let ticks = (u.at.dist(land) / LEAP_SPEED) as u32 + 1;
    let Some(u) = w.units.get_mut(id) else { return };
    u.face = way(u.at, land);
    u.aim = u.face;
    u.go = Go::Flung(land, LEAP_SPEED);
    u.fight.blow = None;
    u.brine.leap_to = Some(land);
    u.brine.leaping = Some((whom, now + ticks));
    u.brine.leap_ready = now + LEAP_RESTS;
    u.busy_until = now + ticks;
    u.play_again(Clip::Special, now);
}
/// Whom it wants most: those who shoot from afar or work, the nearest of them. Without any it fights where it stands.
fn rear(w: &World, rules: &Rules, u: &Unit) -> Option<UnitId> {
    let mut best: Option<(i32, UnitId)> = None;
    for id in prey(w, rules, u.player, u.at, u.radius + LEAP_MOST) {
        let Some(v) = w.units.get(id) else { continue };
        let k = rules.kind(v.kind);
        let soft = k.worker || k.energy > 0 || k.weapons.iter().any(|x| x.reach >= FAR_SHOT);
        let gap = w.gap(rules, u, v);
        if soft && w.sees(u.player, v) && gap >= LEAP_LEAST && best.is_none_or(|b| gap < b.0) {
            best = Some((gap, id));
        }
    }
    best.map(|b| b.1)
}
/// Behind it; if there is no room, beside or before it.
fn landing(w: &World, rules: &Rules, u: &Unit, whom: UnitId) -> Option<Pos> {
    let v = w.units.get(whom)?;
    let k = rules.kind(v.kind);
    let gap = w.gap(rules, u, v);
    if !v.here() || k.flies || k.size.is_some() || !w.enemies(u.player, v.player) || !(LEAP_LEAST..=LEAP_MOST).contains(&gap) {
        return None;
    }
    let here = w.map.get(u.at.tile())?.level;
    let far = u.radius + v.radius + ONE / 16;
    let d = way(u.at, v.at);
    let side = Pos { x: v.at.x - d.y, y: v.at.y + d.x };
    let other = Pos { x: v.at.x + d.y, y: v.at.y - d.x };
    let places = [beyond(u.at, v.at, far), v.at.toward(side, far), v.at.toward(other, far), beyond(u.at, v.at, -far)];
    places
        .into_iter()
        .find(|p| w.map.open_to(p.tile(), Moves::Swims) && w.map[p.tile()].level == here && clear(&w.map, u.at, *p, here))
}
/// Over heads, salt and houses, but not up a cliff and not over rock.
fn clear(map: &Map, from: Pos, to: Pos, level: u8) -> bool {
    let steps = from.dist(to) / (ONE / 2) + 1;
    (1..=steps).all(|i| {
        let p = Pos { x: from.x + (to.x - from.x) * i / steps, y: from.y + (to.y - from.y) * i / steps };
        map.get(p.tile()).is_some_and(|c| c.level <= level && c.ground != Ground::Rock)
    })
}
fn landed(w: &mut World, rules: &Rules, id: UnitId, whom: UnitId, out: &mut Vec<Event>) {
    let now = w.tick;
    let there = w.units.get(whom).is_some_and(Unit::here);
    let Some(u) = w.units.get_mut(id) else { return };
    u.brine.leaping = None;
    u.brine.leap_to = None;
    u.go = Go::Stay;
    if !there {
        return;
    }
    // It leapt for this one, so it goes on with this one.
    u.fight.target = Some(whom);
    let (Some(u), Some(v)) = (w.units.get(id), w.units.get(whom)) else { return };
    if w.gap(rules, u, v) > ONE * 3 / 2 {
        return;
    }
    let (by, at) = (u.player, u.at);
    let damage = rules.kind(u.kind).weapons.first().map_or(0, |x| bite(w, rules, u, x, v) / 2).max(1);
    out.push(Event::Hit { shot: ShotKind::Blow, at, high: false, splash: ONE, on: Some(whom), damage, shield: v.shield > 0 });
    w.asks.hurt.push(Hurt { who: whom, by, by_unit: Some(id), damage, pure: false });
    w.asks.ail.push((whom, Ailment { what: Affliction::Slowed, until: now + FRIGHT, by }));
}
