//! What flies, and what is touched where it lands.

use crate::{aim, settle::Strike};
use sg_contract::*;

/// Lightning leaps so far, on wet ground farther, and each time with three quarters of its strength.
const JUMP: i32 = 5 * ONE / 2;
const JUMP_WET: i32 = 4 * ONE;
/// Half the width of a ray that goes through everybody.
const LINE: i32 = ONE / 6;
/// Who stands so near to the place where a stone falls is hit by it.
const DIRECT: i32 = ONE / 4;

/// Thrown at a place, in an arc: whoever has left is missed. All others follow their target.
pub fn arcs(shot: ShotKind) -> bool {
    matches!(shot, ShotKind::Pile | ShotKind::Bomb | ShotKind::Pearl | ShotKind::Poison)
}

pub fn fly(w: &mut World, rules: &Rules, hits: &mut Vec<Strike>, out: &mut Vec<Event>) {
    let mut landed = Vec::new();
    for id in w.shots.ids() {
        let Some(s) = w.shots.get(id) else { continue };
        let goal = s.target.and_then(|t| w.units.get(t).filter(|b| b.here()).map(|b| (t, b.at, b.radius)));
        let to = goal.map_or(s.to, |g| g.1);
        let near = goal.map_or(0, |g| g.2 * 3 / 4);
        let Some(s) = w.shots.get_mut(id) else { continue };
        s.was = s.at;
        s.to = to;
        s.at = s.at.toward(to, s.speed.max(1));
        if s.at.dist(to) <= near {
            let mut s = s.clone();
            s.to = s.at;
            landed.push(id);
            land(w, rules, &s, goal.map(|g| g.0), hits, out);
        }
    }
    w.shots.retain(|id, _| landed.binary_search(&id).is_err());
}

fn strike(s: &Shot, who: UnitId, from: Pos, half: bool) -> Strike {
    let cut = |v: i32| if half { (v + 1) / 2 } else { v };
    Strike {
        who,
        by: s.player,
        by_unit: s.from_unit,
        shot: s.shot,
        damage: cut(s.damage),
        bonus: s.bonus.map(|(b, v)| (b, cut(v))),
        from,
        splash: if half { 0 } else { s.splash },
        afflicts: s.afflicts,
        near: half,
    }
}

/// At `s.to`. `on`: whom it has followed.
pub fn land(w: &mut World, rules: &Rules, s: &Shot, on: Option<UnitId>, hits: &mut Vec<Strike>, out: &mut Vec<Event>) {
    let at = s.to;
    let foe = |b: &Unit| b.here() && w.enemies(s.player, b.player);
    let level = |b: &Unit| aim::high(rules, b) == s.high;
    let on = on.or_else(|| {
        // Thrown at a place: the nearest to it.
        let there = w.around(at, DIRECT).into_iter().filter_map(|id| w.units.get(id).map(|b| (id, b)));
        let there = there.filter(|(_, b)| s.target.is_none() && foe(b) && level(b));
        there.min_by_key(|(id, b)| (b.at.dist(at) - b.radius, *id)).map(|r| r.0)
    });
    match on {
        Some(on) => hits.push(strike(s, on, s.from, false)),
        None => out.push(Event::Hit { shot: s.shot, at, high: s.high, splash: s.splash, on: None, damage: 0, shield: false }),
    }
    if s.splash > 0 {
        for id in w.around(at, s.splash) {
            if Some(id) != on && w.units.get(id).is_some_and(|b| foe(b) && level(b)) {
                hits.push(strike(s, id, at, true));
            }
        }
    }
    if let Some(on) = on
        && s.jumps > 0
    {
        jump(w, rules, s, on, hits, out);
    }
    // Only who was told to shoot at the ground breaks wrecks: others are glad of them.
    let meant = w.units.get(s.from_unit).is_some_and(|u| matches!(u.order(), Some(Order::AttackGround(_))));
    if meant && s.target.is_none() && !s.high {
        for (_, x) in w.wrecks.iter_mut() {
            if x.at.dist(at) <= s.splash.max(ONE) {
                x.hp -= s.damage;
            }
        }
    }
}

fn jump(w: &World, rules: &Rules, s: &Shot, on: UnitId, hits: &mut Vec<Strike>, out: &mut Vec<Event>) {
    let weapon = rules.kind(s.kind).weapons.iter().find(|x| x.shot == s.shot);
    let mut touched = vec![on];
    let mut s = s.clone();
    for _ in 0..s.jumps {
        let Some(from) = touched.last().and_then(|id| w.units.get(*id)).map(|u| u.at) else { return };
        let wet = w.map.get(from.tile()).is_some_and(|c| c.wet);
        let next = w.around(from, if wet { JUMP_WET } else { JUMP }).into_iter().filter(|id| !touched.contains(id));
        let next = next
            .filter_map(|id| w.units.get(id).map(|b| (id, b)))
            .filter(|(_, b)| w.enemies(s.player, b.player) && b.here() && weapon.is_none_or(|x| aim::fits(x, aim::high(rules, b))));
        let Some((id, to)) = next.map(|(id, b)| (id, b.at)).min_by_key(|(id, p)| (p.dist(from), *id)) else { return };
        s.damage = (s.damage * 3 + 2) / 4;
        s.bonus = s.bonus.map(|(b, v)| (b, v * 3 / 4));
        out.push(Event::Jump { shot: s.shot, from, to });
        hits.push(strike(&s, id, from, false));
        touched.push(id);
    }
}

/// Everybody between `from` and `to`, all in full.
pub fn line(w: &World, rules: &Rules, s: &Shot, hits: &mut Vec<Strike>) {
    let (dx, dy) = (i64::from(s.to.x - s.from.x), i64::from(s.to.y - s.from.y));
    let len = i64::from(s.from.dist(s.to)).max(1);
    let middle = Pos { x: (s.from.x + s.to.x) / 2, y: (s.from.y + s.to.y) / 2 };
    for id in w.around(middle, len as i32 / 2 + LINE) {
        let Some(b) = w.units.get(id) else { continue };
        // Whoever flies at another height is not in the way.
        if !b.here() || !w.enemies(s.player, b.player) || aim::high(rules, b) != s.high {
            continue;
        }
        let (bx, by) = (i64::from(b.at.x - s.from.x), i64::from(b.at.y - s.from.y));
        let (along, beside) = ((bx * dx + by * dy) / len, ((bx * dy - by * dx) / len).abs());
        let r = i64::from(b.radius);
        if along >= -r && along <= len + r && beside <= r + i64::from(LINE) {
            hits.push(strike(s, id, s.from, false));
        }
    }
}
