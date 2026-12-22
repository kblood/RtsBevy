//! The small art of a fight: all at one target, workers and towers in reach first, the wounded a few steps back. Only a sharp player does all
//! of it, an even one a little.

use crate::{
    eyes::{Eyes, HARASS, SCOUT, Seen, at_ease, near},
    hand::Hand,
};
use sg_contract::*;

/// More than this it doesn't look after in one thought.
const MOST: usize = 60;
/// A wounded one is taken back once in so long.
const REST: u32 = secs(9);
/// So many shoot at one, at most.
const AT_ONE: usize = 7;

pub fn step(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    if e.skill == Skill::Calm || e.foes.is_empty() {
        return;
    }
    let men: Vec<Seen> = e
        .fighters()
        .filter(|(id, u)| at_ease(u) && !matches!(u.mind.group, SCOUT | HARASS) && hand.free(*id))
        .filter(|(_, u)| !matches!(u.order(), Some(Order::Move(_))) && e.foes.iter().any(|f| near(f.1.at, u.at, 9)))
        .take(MOST)
        .collect();
    if men.is_empty() {
        return;
    }
    if e.skill == Skill::Sharp {
        spare_wounded(e, mind, hand, &men);
    }
    focus(e, mind, hand, &men);
}

fn spare_wounded(e: &Eyes, mind: &Mind, hand: &mut Hand, men: &[Seen]) {
    let back = mind.post.unwrap_or(e.home);
    for (id, u) in men {
        let k = e.kind(u);
        // The very large and the very cheap fight on; and nobody runs from a building.
        let hurt = u.hp * 100 < e.rules.most_hp(u) * 32 && u.fight.last_hurt + HZ > e.now && u.fight.last_hurt > 0;
        if !hurt || e.worth(u.kind) < 60 || k.body == Body::Huge || u.mind.cast + REST > e.now {
            continue;
        }
        let Some((_, foe)) = e.foes.iter().filter(|f| e.power(f.1) > 0 && near(f.1.at, u.at, 6)).min_by_key(|f| f.1.at.dist2(u.at)) else { continue };
        // From quick ones it can't get away; better to die fighting.
        if k.speed * 10 < e.kind(foe).speed * 9 && e.reach(foe, |_| true) < ONE {
            continue;
        }
        let to = u.at.toward(back, 5 * ONE);
        hand.note(*id);
        hand.one(*id, Order::Move(to));
        hand.then(vec![*id], Order::AttackMove(foe.at));
    }
}

/// How gladly one shoots at it: soon down, dangerous, dear.
fn good(e: &Eyes, foe: &Unit) -> i32 {
    let k = e.kind(foe);
    let left = (foe.hp + foe.shield).max(1);
    let worth = if k.worker {
        90
    } else if k.size.is_some() {
        if k.weapons.is_empty() { 5 } else { 110 }
    } else {
        e.worth(foe.kind).max(30) + if k.abilities.is_empty() { 0 } else { 30 }
    };
    // Those who are shut up in their shell can wait.
    worth * 100 / left * if foe.set && k.key == "bulwark" { 1 } else { 3 }
}

fn focus(e: &Eyes, mind: &Mind, hand: &mut Hand, men: &[Seen]) {
    let me = e.w.player(e.me);
    let mut on: Vec<(UnitId, usize)> = Vec::new();
    let mut said: Vec<(UnitId, Vec<UnitId>)> = Vec::new();
    let there = mind.attacking.or(mind.post).unwrap_or(e.home);
    for (id, u) in men {
        if !hand.free(*id) {
            continue;
        }
        // An even player looks after half of them.
        if e.skill == Skill::Even && !id.0.is_multiple_of(2) {
            continue;
        }
        let k = e.kind(u);
        let reach = |air: bool| k.weapons.iter().filter(|w| if air { w.air } else { w.ground }).map(|w| e.rules.reach_of(u, me, w)).max();
        let slack = if k.speed > 0 { 3 * ONE / 2 } else { 0 };
        let mut best: Option<(i32, UnitId)> = None;
        for (f, foe) in &e.foes {
            let Some(reach) = reach(e.kind(foe).flies) else { continue };
            // Blades take who is before them; only those who shoot can choose.
            let most = if reach < ONE { ONE } else { reach + slack };
            if foe.at.dist(u.at) > most + u.radius + foe.radius || e.w.gap(e.rules, u, foe) > most {
                continue;
            }
            let many = on.iter().find(|o| o.0 == *f).map_or(0, |o| o.1);
            if many >= AT_ONE && e.kind(foe).size.is_none() {
                continue;
            }
            let score = good(e, foe) + many.min(4) as i32 * 12 - e.w.gap(e.rules, u, foe) * 10 / ONE;
            if best.is_none_or(|b| b.0 < score) {
                best = Some((score, *f));
            }
        }
        let Some((_, f)) = best else { continue };
        match on.iter_mut().find(|o| o.0 == f) {
            Some(o) => o.1 += 1,
            None => on.push((f, 1)),
        }
        if u.fight.target == Some(f) || matches!(u.order(), Some(Order::Attack(x)) if *x == f) || u.fight.blow.is_some() {
            continue;
        }
        match said.iter_mut().find(|s| s.0 == f) {
            Some(s) => s.1.push(*id),
            None => said.push((f, vec![*id])),
        }
    }
    for (f, who) in said {
        hand.order(who.clone(), Order::Attack(f));
        hand.then(who, Order::AttackMove(there));
    }
}
