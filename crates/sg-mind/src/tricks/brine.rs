//! Brine: the sea is called when a fight hangs in the balance, Bulwarks shut themselves up, Anglers wait on the ways, ink, arms and jaws.

use super::*;
use crate::{
    army,
    eyes::{HOME, SCOUT},
};

pub fn step(e: &Eyes, mind: &mut Mind, hand: &mut Hand) {
    tide(e, mind, hand);
    dig(e, mind, hand);
    ink(e, hand);
    arms(e, hand);
    puff(e, hand);
}

fn tide(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    let left = e.w.tide.turns.saturating_sub(e.now);
    // Soon it comes by itself; or it is high and stays.
    if if e.high_tide() { left > secs(4) } else { left < secs(14) } {
        return;
    }
    let Some((altar, _)) = who(e, hand, Ability::CallTide).first().copied() else { return };
    let fight = army::front(e).filter(|_| mind.charge).is_some_and(|at| {
        let (ours, theirs) = army::balance(e, at);
        theirs > 200 && ours * 2 > theirs
    });
    let home = e.mains.iter().any(|(_, m)| e.foe_power(m.at, 14) > 250);
    // Many eggs that are ripe and only wait for water.
    let ripe = e.buildings().flat_map(|(_, u)| &u.brine.eggs).filter(|x| x.1 <= e.now && e.fights(x.0)).count();
    if fight || home || (ripe >= 14 && e.skill == Skill::Sharp && left > secs(25)) {
        hand.cast(altar, Ability::CallTide, Target::None);
    }
}

fn dig(e: &Eyes, mind: &Mind, hand: &mut Hand) {
    for s in who(e, hand, Ability::Set) {
        let (id, u) = s;
        let foes = e.foe_power(u.at, 7);
        if e.is(u, "bulwark") {
            let low = u.hp * 100 < e.rules.most_hp(u) * 70;
            if u.set {
                if (foes == 0 || !hurt_lately(e, u, secs(4))) && u.mind.cast + secs(4) < e.now {
                    set(hand, s);
                }
            } else if low && foes > 60 && hurt_lately(e, u, HZ * 3 / 2) && !matches!(u.order(), Some(Order::Move(_))) {
                set(hand, s);
            }
        } else if e.is(u, "angler") {
            // Every second one goes along with the army, the others wait at home.
            let guard = id.0.is_multiple_of(2);
            if u.set {
                let called = !guard && mind.attacking.is_some() && u.mind.group == HOME && foes == 0;
                if called && u.mind.cast + secs(20) < e.now {
                    set(hand, s);
                }
                continue;
            }
            if !resting(u, hand, id) || foes > 0 || u.mind.group != HOME || (!guard && mind.attacking.is_some()) {
                continue;
            }
            let at = lair(e, mind, id);
            if near(u.at, at, 2) || (near(u.at, at, 6) && u.order().is_none()) {
                set(hand, s);
            } else if u.order().is_none() {
                hand.one(id, Order::Move(at));
            }
        }
    }
}
/// On the way before the post, each a little aside.
pub fn lair(e: &Eyes, mind: &Mind, id: UnitId) -> Pos {
    let post = mind.post.unwrap_or(e.home);
    let ahead = post.toward(e.foe_home(), (2 + (id.0 / 2 % 4) as i32) * ONE);
    let side = ((id.0 / 2 % 5) as i32 - 2) * ONE;
    let at = Pos { x: ahead.x + side, y: ahead.y - side / 2 };
    if e.w.map.walkable(at.tile()) { at } else { post }
}

fn ink(e: &Eyes, hand: &mut Hand) {
    let reach = e.rules.ability(Ability::Ink).map_or(6 * ONE, |r| r.reach);
    let mut inked: Vec<Pos> = e.w.zones.iter().filter(|(_, z)| z.kind == ZoneKind::Ink && z.player == e.me).map(|(_, z)| z.at).collect();
    for (id, u) in who(e, hand, Ability::Ink) {
        // Those who shoot from afar are the ones to blind.
        let far = |_: &Unit, k: &Kind| k.weapons.iter().any(|w| w.reach > 5 * ONE / 2);
        if let Some((at, n)) = crowd(e, u.at, reach + ONE, 3, far)
            && n >= 4
            && !inked.iter().any(|z| near(*z, at, 4))
        {
            inked.push(at);
            hand.cast(id, Ability::Ink, Target::Place(at));
        }
    }
}

fn arms(e: &Eyes, hand: &mut Hand) {
    let mut held: Vec<UnitId> = Vec::new();
    for (a, slack, least) in [(Ability::Swallow, 2 * ONE, 100), (Ability::Grab, ONE, 110)] {
        let reach = e.rules.ability(a).map_or(ONE, |r| r.reach) + slack;
        for (id, u) in who(e, hand, a) {
            if u.mind.group == SCOUT || (a == Ability::Swallow && u.brine.swallowed.is_some()) {
                continue;
            }
            let good = |f: &Unit, k: &Kind| k.size.is_none() && !k.flies && k.body != Body::Huge && !f.has(Affliction::Held, e.now) && f.rig.drag.is_none();
            if let Some((f, _)) = dearest(e, u, reach, least, good)
                && !held.contains(&f)
            {
                held.push(f);
                hand.cast(id, a, Target::Unit(f));
            }
        }
    }
}

fn puff(e: &Eyes, hand: &mut Hand) {
    let mut there: Vec<Pos> = e.w.zones.iter().filter(|(_, z)| z.kind == ZoneKind::Poison && z.player == e.me).map(|(_, z)| z.at).collect();
    for (id, u) in who(e, hand, Ability::Puff) {
        let under = e.foes.iter().filter(|(_, f)| e.kind(f).size.is_none() && near(f.at, u.at, 2)).count();
        if under >= 3 && !there.iter().any(|z| near(*z, u.at, 2)) {
            there.push(u.at);
            hand.cast(id, Ability::Puff, Target::None);
        } else if let Some((at, n)) = crowd(e, u.at, 7 * ONE, 2, |_, _| true)
            && n >= 3
            && resting(u, hand, id)
        {
            hand.one(id, Order::Move(at));
        }
    }
}
